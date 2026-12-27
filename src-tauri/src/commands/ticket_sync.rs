//! The synchronization of the tickets of a chantier from Notion: the setup of their database, its start, and its stop.
//! todai only reads Notion.

use std::{
    collections::{BTreeMap, HashSet},
    sync::{Mutex, PoisonError},
};

use jiff::Timestamp;
use rusqlite::{named_params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::{ipc::Channel, State};

use crate::{
    commands::{
        chantier_refresh::connection,
        chantiers::{self, answered, no_access, read_unknown, refused},
        notion::connected_workspace_id,
        planning::not_found,
        scope_history,
        sprint_teams::{self, TeamChoice},
        sprints::{today, IS_FROM_NOTION},
        synced_tickets::{
            self, count_stop, is_unused, known, synced_chantiers, Departures, Known, PullRequests,
            SyncScope, SyncStop, TicketSync,
        },
        ticket_places::{Fate, Move, Places, ReadChantiers},
        ticket_statuses,
    },
    database::models::DbTimestamp,
    errors::Result,
    integrations::IntegrationProblem,
    notion::{
        rules,
        setup::{self, RelatedDatabase, TicketColumns},
        teams::{self, Team},
        tickets::{AskedTickets, FetchedTicket, TicketStatusesInfo, TicketsAnswer, TicketsOf},
        Notion,
    },
    secrets::{Keychain, SecretStore},
    state::AppState,
    team::files::{DataSourceId, NotionName, NotionTickets, PageId, SprintTeams},
};

/// What can be picked for the tickets of the workspace.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TicketSetupChoices {
    /// The databases that the chantiers have a relation to, the best one first. Empty if there's none.
    pub databases: Vec<RelatedDatabase>,
    /// The one that `columns` are of.
    pub data_source_id: Option<DataSourceId>,
    pub columns: Option<TicketColumns>,
}

/// The databases that can be the one of the tickets, with the columns of `data_source_id`, else of the one in use, else
/// of the best one. Fails if the workspace isn't connected, or if Notion couldn't be asked.
#[tauri::command]
pub async fn get_ticket_setup_choices(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    data_source_id: Option<DataSourceId>,
) -> Result<TicketSetupChoices> {
    choices(&state, &notion, &*keychain, data_source_id).await
}

/// Changes the setup of the tickets of the workspace. With another database, the synchronization of all the chantiers and
/// sprints stops, as with `stop_ticket_sync`.
#[tauri::command]
pub async fn set_ticket_setup(state: State<'_, AppState>, setup: NotionTickets) -> Result<()> {
    let mut db = state.db()?;
    set_setup(&mut db, setup, Timestamp::now().as_second())
}

/// The tickets of a chantier or of a sprint in Notion, before its synchronization starts.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ReadyTickets {
    pub count: u32,
    pub finished: u32,
    /// Those that the user has in Notion.
    pub mine: u32,
    /// For a chantier, those that are already in another synced one: they stay there.
    pub elsewhere: u32,
    /// Those that go from a sprint to another one.
    pub moving: u32,
    /// The names of the chantiers to add.
    pub new_chantiers: Vec<String>,
    /// Those that the user deleted once synced: they stay deleted.
    pub deleted: u32,
    /// For a sprint that's already synced, those that its new teams take out of the synchronization.
    pub left: Departures,
    /// The regular tickets with a link to one of these pages.
    pub linked: Vec<LinkedTicket>,
}

/// The teams that the tickets of a sprint have in Notion, to pick those that are synced.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SprintTeamChoices {
    /// The columns of the tickets that can tell their teams: empty if there's none, as far as the token can tell.
    pub columns: Vec<NotionName>,
    /// The one that all the rest is of. `None` if none is suggested, or if the token can't read its teams.
    pub column: Option<NotionName>,
    /// By name, those of the user first.
    pub teams: Vec<TeamToPick>,
    pub groups: Vec<TicketGroup>,
    /// The teams to pick first.
    pub suggested: Vec<PageId>,
    /// Whether to also pick the tickets without a team first.
    pub suggests_without_team: bool,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TeamToPick {
    #[serde(flatten)]
    pub team: Team,
    /// Whether the user is in it.
    pub is_mine: bool,
}

/// The tickets of a sprint that have the same teams.
#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TicketGroup {
    /// Sorted.
    pub team_ids: Vec<PageId>,
    /// Whether the user has them: they're synced whatever their teams.
    pub is_mine: bool,
    pub count: u32,
}

/// A regular ticket that can become the one of its page.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkedTicket {
    pub id: String,
    pub title: String,
    pub completed: bool,
    pub chantier_id: Option<String>,
    /// Two of them can have the same one.
    pub page_id: PageId,
    /// Empty for an untitled page.
    pub page_title: String,
    pub is_page_finished: bool,
}

/// The regular ticket `id`, that becomes the one of the page `page_id`, which it links to.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct PickedTicket {
    pub id: String,
    pub page_id: PageId,
}

/// What was last read, kept until the user confirms: there can be more than a thousand tickets.
#[derive(Default)]
pub struct LastReadTickets(Mutex<Option<ReadTickets>>);

struct ReadTickets {
    workspace_id: String,
    scope: SyncScope,
    page_id: PageId,
    setup: NotionTickets,
    /// Those that a sprint takes. `None` if it takes them all, and for a chantier.
    teams: Option<TeamChoice>,
    tickets: Vec<FetchedTicket>,
    /// The others of the sprint that the workspace has: they may have to leave.
    others: Vec<FetchedTicket>,
    /// Those that the workspace doesn't have, for the tickets of a sprint.
    chantiers: ReadChantiers,
    statuses: TicketStatusesInfo,
    pull_requests: PullRequests,
    /// When it started.
    at: Timestamp,
}

/// The tickets that Notion has in a sprint, as last read to pick its teams: not to read them again once they're picked.
#[derive(Default)]
pub struct LastReadSprint(Mutex<Option<ReadSprint>>);

#[derive(Clone)]
struct ReadSprint {
    workspace_id: String,
    page_id: PageId,
    setup: NotionTickets,
    /// The ID of the one that tells their teams.
    column: String,
    tickets: Vec<FetchedTicket>,
    statuses: TicketStatusesInfo,
    at: Timestamp,
}

/// Reads the teams that the tickets of the sprint `id` can have in Notion, by the column `column` or else by the one that
/// the sprints already use or the best one, with these tickets, as `read_tickets_to_sync`.
#[tauri::command]
#[expect(
    clippy::too_many_arguments,
    reason = "Tauri gives each state and each input of a command as a parameter"
)]
pub async fn read_sprint_teams(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    last_read: State<'_, LastReadSprint>,
    id: String,
    setup: NotionTickets,
    column: Option<String>,
    on_read: Channel<usize>,
) -> Result<SprintTeamChoices> {
    let on_read = |count| tell(&on_read, count);
    let (choices, read) =
        team_choices(&state, &notion, &*keychain, &id, setup, column, on_read).await?;
    last_read.replace(read);
    Ok(choices)
}

/// Tells the window how many tickets were read.
fn tell(on_read: &Channel<usize>, count: usize) {
    // It may be closed meanwhile
    if let Err(error) = on_read.send(count) {
        log::debug!("Could not tell how many tickets were read: {error}");
    }
}

/// Reads all the tickets of `scope` in Notion with `setup`, telling `on_read` how many were read, as
/// it goes. Nothing changes until `start_ticket_sync`. Fails if one of them couldn't be read. For a sprint, `teams` tells
/// which ones it has: all of them by default.
#[tauri::command]
#[expect(
    clippy::too_many_arguments,
    reason = "Tauri gives each state and each input of a command as a parameter"
)]
pub async fn read_tickets_to_sync(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    last_read: State<'_, LastReadTickets>,
    last_sprint: State<'_, LastReadSprint>,
    scope: SyncScope,
    setup: NotionTickets,
    teams: Option<SprintTeams>,
    on_read: Channel<usize>,
) -> Result<ReadyTickets> {
    let to_read = ToRead {
        scope,
        setup,
        teams,
        known: last_sprint.get(),
    };
    let on_read = |count| tell(&on_read, count);
    let read = read(&state, &notion, &*keychain, to_read, on_read).await?;
    let user_id = connection(&state)?.map(|(_, user_id)| user_id);
    let ready = ready(&*state.db()?, &read, user_id.as_deref())?;
    last_read.replace(Some(read));
    Ok(ready)
}

/// Starts to sync the tickets of `scope`, as `read_tickets_to_sync` last read them: all of them are written, with the
/// chantiers that they need, or none. The regular tickets `picked` become those of their page.
#[tauri::command]
pub async fn start_ticket_sync(
    state: State<'_, AppState>,
    last_read: State<'_, LastReadTickets>,
    last_sprint: State<'_, LastReadSprint>,
    scope: SyncScope,
    picked: Vec<PickedTicket>,
) -> Result<()> {
    let _refreshing = state.refreshing().await;
    let read = last_read
        .replace(None)
        .filter(|read| read.scope == scope)
        .ok_or_else(|| refused("The tickets were not read: open the window again"))?;
    if connected_workspace_id(&state)? != read.workspace_id {
        return Err(refused("Another workspace was opened meanwhile"));
    }
    let mut db = state.db()?;
    let result = start(&mut db, &read, &picked, Timestamp::now().as_second());
    match &result {
        Ok(()) => {
            log::info!("Started to sync {} tickets from Notion", read.tickets.len());
            last_sprint.replace(None);
        }
        // To try again
        Err(_) => {
            last_read.replace(Some(read));
        }
    }
    result
}

/// How many tickets `stop_ticket_sync` would delete, and keep.
#[tauri::command]
pub async fn count_ticket_sync_stop(
    state: State<'_, AppState>,
    scope: SyncScope,
) -> Result<SyncStop> {
    count_stop(&*state.db()?, &scope)
}

/// Stops the synchronization of the tickets of `scope`: those that nobody used are deleted, and the others become regular
/// tickets, still in it, unless another synced chantier or sprint has them.
#[tauri::command]
pub async fn stop_ticket_sync(state: State<'_, AppState>, scope: SyncScope) -> Result<SyncStop> {
    let mut db = state.db()?;
    let transaction = db.transaction()?;
    let now = Timestamp::now().as_second();
    let stopped = synced_tickets::stop(&transaction, &[scope], now)?;
    transaction.commit()?;
    Ok(stopped)
}

/// Restores the synced tickets of `scope` that the user deleted, returning how many. The next check reads them all, as
/// they may have changed since.
#[tauri::command]
pub async fn restore_synced_tickets(state: State<'_, AppState>, scope: SyncScope) -> Result<usize> {
    let mut db = state.db()?;
    restore(&mut db, &scope, Timestamp::now().as_second())
}

impl LastReadTickets {
    fn replace(&self, read: Option<ReadTickets>) -> Option<ReadTickets> {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::replace(&mut *last, read)
    }
}

impl LastReadSprint {
    fn get(&self) -> Option<ReadSprint> {
        let last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        last.clone()
    }

    fn replace(&self, read: Option<ReadSprint>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = read;
    }
}

async fn choices(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    data_source_id: Option<DataSourceId>,
) -> Result<TicketSetupChoices> {
    let workspace_id = connected_workspace_id(state)?;
    let (chantiers, current) = {
        let db = state.db()?;
        let chantiers = setup::load(&db)?.ok_or_else(no_database)?;
        (chantiers, setup::load_tickets(&db)?)
    };
    let schema_of = async |id: &DataSourceId| {
        let result = notion.fresh_schema(secrets, &workspace_id, id.as_str());
        answered(state, &workspace_id, result.await)?.ok_or_else(no_access)
    };
    let schema = schema_of(&chantiers.data_source_id).await?;
    let databases = setup::ticket_databases(&schema, &chantiers);
    let in_use = current.as_ref().map(|current| &current.data_source_id);
    let wanted = data_source_id.as_ref().or(in_use);
    let found = databases
        .iter()
        .find(|it| Some(&it.data_source_id) == wanted)
        .or(databases.first())
        .cloned();
    let Some(found) = found else {
        return Ok(TicketSetupChoices {
            databases,
            data_source_id: None,
            columns: None,
        });
    };
    let id = found.data_source_id.clone();
    let schema = schema_of(&id).await?;
    let rule = rules::set_for(&*state.db()?, id.as_str())?;
    let current = current.filter(|current| current.data_source_id == id);
    let columns =
        setup::ticket_columns(schema, &found, &chantiers, current.as_ref(), rule.as_ref());
    Ok(TicketSetupChoices {
        databases,
        data_source_id: Some(id),
        columns: Some(columns),
    })
}

fn no_database() -> crate::errors::TodaiError {
    refused("This workspace has no Notion database for its chantiers")
}

fn set_setup(db: &mut Connection, mut tickets: NotionTickets, now: DbTimestamp) -> Result<()> {
    tickets.check()?;
    if setup::load(db)?.is_none() {
        return Err(no_database());
    }
    let current = setup::load_tickets(db)?;
    // Nothing to share with the team then
    if current.as_ref() == Some(&tickets) {
        return Ok(());
    }
    let transaction = db.transaction()?;
    if current.is_some_and(|current| current.data_source_id != tickets.data_source_id) {
        synced_tickets::stop_all(&transaction, now)?;
    }
    setup::save_tickets(&transaction, Some(&tickets), now)?;
    transaction.commit()?;
    Ok(())
}

/// The page of `scope`, and whether its tickets are synced. Fails without one, or once it's gone for a sprint.
pub(super) fn scope_page(db: &Connection, scope: &SyncScope) -> Result<(PageId, bool)> {
    let (kind, query) = match scope {
        SyncScope::Chantier { .. } => (
            "Chantier",
            "SELECT notion_page_id, sync_tickets FROM chantiers WHERE id = ?1 AND deleted_at IS NULL"
                .to_string(),
        ),
        SyncScope::Sprint { .. } => (
            "Sprint",
            format!(
                "SELECT CASE WHEN {IS_FROM_NOTION} THEN notion_page_id END, sync_tickets FROM sprints
                 WHERE id = ?1 AND deleted_at IS NULL"
            ),
        ),
    };
    let (page_id, is_synced): (Option<String>, bool) = db
        .prepare_cached(&query)?
        .query_row([scope.id()], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?
        .ok_or_else(|| not_found(kind, scope.id()))?;
    let page_id = page_id.ok_or_else(|| {
        refused(format!(
            "This {} isn't linked to Notion",
            kind.to_lowercase()
        ))
    })?;
    Ok((page_id.try_into()?, is_synced))
}

/// Where the tickets of `scope` would go, once synced.
fn places_once_synced(
    db: &Connection,
    scope: &SyncScope,
    teams: Option<&TeamChoice>,
    now: DbTimestamp,
) -> Result<Places> {
    // Dropped, so rolled back
    let transaction = db.unchecked_transaction()?;
    start_places(&transaction, scope, teams, now)
}

/// Turns on the synchronization of `scope`, with these `teams` for a sprint, and tells where its tickets go.
fn start_places(
    db: &Connection,
    scope: &SyncScope,
    teams: Option<&TeamChoice>,
    now: DbTimestamp,
) -> Result<Places> {
    scope.turn_on(db, now)?;
    if let SyncScope::Sprint { id } = scope {
        sprint_teams::save(db, id, teams, now)?;
    }
    let places = Places::load(db, today()?)?;
    Ok(match scope {
        SyncScope::Chantier { .. } => places,
        SyncScope::Sprint { .. } => places.starting(),
    })
}

/// Asks Notion for the pull requests of `tickets` that `pull_requests` doesn't know: see `PullRequests::to_ask`.
pub(super) async fn ask_pull_requests(
    notion: &Notion,
    secrets: &impl SecretStore,
    workspace_id: &str,
    setup: &NotionTickets,
    tickets: &[FetchedTicket],
    pull_requests: &mut PullRequests,
    again: bool,
) -> std::result::Result<(), IntegrationProblem> {
    let pages = || tickets.iter().map(|ticket| &ticket.page);
    let to_ask = pull_requests.to_ask(pages(), again);
    if to_ask.is_empty() {
        return Ok(());
    }
    let answered = notion
        .fetch_pull_requests(secrets, workspace_id, setup, &to_ask)
        .await?;
    pull_requests.add(pages(), &to_ask, answered);
    Ok(())
}

/// Those of `scope`, whose page is `page_id`, edited since `edited_since`, if set.
pub(super) fn tickets_of<'a>(
    scope: &SyncScope,
    page_id: &'a PageId,
    edited_since: Option<Timestamp>,
) -> TicketsOf<'a> {
    match scope {
        SyncScope::Chantier { .. } => TicketsOf::Chantier {
            page_id,
            edited_since,
        },
        SyncScope::Sprint { .. } => TicketsOf::Sprint {
            page_id,
            edited_since,
        },
    }
}

/// All the tickets `asked` for, with what tells their statuses. Fails if one of them couldn't be read.
async fn read_all(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    workspace_id: &str,
    setup: &NotionTickets,
    asked: AskedTickets<'_>,
    on_read: impl Fn(usize) + Send,
) -> Result<(Vec<FetchedTicket>, TicketStatusesInfo)> {
    let result = notion
        .fetch_tickets(secrets, workspace_id, setup, asked, on_read)
        .await
        .and_then(|answer| match answer {
            TicketsAnswer::Found {
                problem: Some(problem),
                ..
            } => Err(problem),
            answer => Ok(answer),
        });
    match answered(state, workspace_id, result)? {
        TicketsAnswer::Found {
            tickets,
            statuses,
            is_complete: true,
            ..
        } => Ok((tickets, statuses)),
        TicketsAnswer::Found { .. } => {
            Err(refused("Some of these tickets could not be read in Notion"))
        }
        TicketsAnswer::MissingColumns(names) => Err(refused(format!(
            "{:?} is no longer in the {} database",
            names.join(", "),
            setup.title
        ))),
        TicketsAnswer::NoSprints => Err(refused(format!(
            "The {} database has no relation to your sprints",
            setup.title
        ))),
        TicketsAnswer::NoTeams(name) => Err(refused(format!(
            "todai can't read the teams of {name:?} in the {} database anymore",
            setup.title
        ))),
        TicketsAnswer::NoAccess => Err(no_access()),
    }
}

/// The columns that tell the teams of the tickets: `column`, if any, and those that the synced sprints already need.
fn team_columns_with(db: &Connection, column: Option<&NotionName>) -> Result<Vec<NotionName>> {
    let mut columns = sprint_teams::columns(db)?;
    columns.retain(|known| Some(&known.id) != column.map(|column| &column.id));
    columns.extend(column.cloned());
    Ok(columns)
}

/// The teams to pick for the sprint `id`, with its tickets unless no column tells their teams.
async fn team_choices(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    id: &str,
    mut setup: NotionTickets,
    column: Option<String>,
    on_read: impl Fn(usize) + Send,
) -> Result<(SprintTeamChoices, Option<ReadSprint>)> {
    setup.check()?;
    let _refreshing = state.refreshing().await;
    let (workspace_id, user_id) =
        connection(state)?.ok_or_else(|| refused("Connect Notion first"))?;
    let scope = SyncScope::Sprint { id: id.into() };
    let (page_id, is_synced, sprints, database, own, last) = {
        let db = state.db()?;
        let (page_id, is_synced) = scope_page(&db, &scope)?;
        let sprints = setup::load_sprints(&db)?.map(|sprints| sprints.data_source_id);
        let database = setup::load(&db)?.ok_or_else(no_database)?;
        let own = sprint_teams::load(&db, id)?;
        let last = sprint_teams::last(&db, id)?;
        (page_id, is_synced, sprints, database, own, last)
    };
    let source = setup.data_source_id.as_str();
    let schema = notion.fresh_schema(secrets, &workspace_id, source).await;
    let schema = answered(state, &workspace_id, schema)?.ok_or_else(no_access)?;
    let mut known = vec![&database.data_source_id];
    known.extend(&sprints);
    let columns = teams::team_columns(&schema, &setup, &known);
    let used = |choice: &Option<TeamChoice>| choice.as_ref().map(|it| it.teams.column.id.clone());
    let wanted = [column, used(&own), used(&last)].into_iter().flatten();
    let found = wanted
        .filter_map(|id| columns.iter().find(|column| column.id == id))
        .next()
        .or_else(|| teams::named_after_teams(&columns))
        .cloned();
    let teams = match found.as_ref().and_then(|it| schema.relation(&it.id)) {
        Some((source, _)) => {
            let source = source.try_into()?;
            let result = notion.fetch_teams(secrets, &workspace_id, &source);
            answered(state, &workspace_id, result.await)?
        }
        None => None,
    };
    let (Some(column), Some(mut teams)) = (found, teams) else {
        let nothing = SprintTeamChoices {
            columns,
            column: None,
            teams: Vec::new(),
            groups: Vec::new(),
            suggested: Vec::new(),
            suggests_without_team: false,
        };
        return Ok((nothing, None));
    };

    let read_columns = team_columns_with(&*state.db()?, Some(&column))?;
    let asked = AskedTickets {
        of: tickets_of(&scope, &page_id, None),
        sprints: sprints.as_ref(),
        teams: &read_columns,
        needed_team: Some(&column),
    };
    let at = Timestamp::now();
    let read = read_all(
        state,
        notion,
        secrets,
        &workspace_id,
        &setup,
        asked,
        on_read,
    );
    let (tickets, statuses) = read.await?;
    let groups = ticket_groups(&tickets, &column, &user_id);
    // Those that the database didn't give
    for id in groups.iter().flat_map(|group| &group.team_ids) {
        if !teams.iter().any(|team| team.id == *id) {
            teams.push(Team {
                id: id.clone(),
                name: String::new(),
                people: Vec::new(),
            });
        }
    }
    let mut teams: Vec<TeamToPick> = teams
        .into_iter()
        .map(|team| TeamToPick {
            is_mine: team.people.contains(&user_id),
            team,
        })
        .collect();
    teams.sort_by_cached_key(|it| {
        (
            !it.is_mine,
            it.team.name.to_lowercase(),
            it.team.id.to_string(),
        )
    });
    let of_column = |choice: Option<TeamChoice>| {
        let teams = choice.map(|choice| choice.teams);
        teams.filter(|teams| teams.column.id == column.id)
    };
    let (suggested, suggests_without_team) =
        first_picked(&teams, of_column(own), is_synced, of_column(last));
    let choices = SprintTeamChoices {
        columns,
        teams,
        groups,
        suggested,
        suggests_without_team,
        column: Some(column.clone()),
    };
    let read = ReadSprint {
        workspace_id,
        page_id,
        setup,
        column: column.id,
        tickets,
        statuses,
        at,
    };
    Ok((choices, Some(read)))
}

/// The `tickets` by their teams, as `column` tells them, with those of the user apart.
fn ticket_groups(
    tickets: &[FetchedTicket],
    column: &NotionName,
    user_id: &str,
) -> Vec<TicketGroup> {
    let mut groups: BTreeMap<(Vec<String>, bool), TicketGroup> = BTreeMap::new();
    for FetchedTicket { page, .. } in tickets {
        let mut team_ids = page
            .related_by(&column.id)
            .map(|teams| teams.ids.clone())
            .unwrap_or_default();
        team_ids.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        let is_mine = page.people.iter().any(|person| person.id == user_id);
        let key = (team_ids.iter().map(PageId::to_string).collect(), is_mine);
        let group = groups.entry(key).or_insert(TicketGroup {
            team_ids,
            is_mine,
            count: 0,
        });
        group.count += 1;
    }
    groups.into_values().collect()
}

/// Which of `teams` to pick first, and whether to with the tickets without a team: those of the sprint, `own`, then those
/// of the `last` one, then those of the user. A sprint that's already synced without any has all its tickets.
fn first_picked(
    teams: &[TeamToPick],
    own: Option<SprintTeams>,
    is_synced: bool,
    last: Option<SprintTeams>,
) -> (Vec<PageId>, bool) {
    let ids = |is_picked: &dyn Fn(&TeamToPick) -> bool| -> Vec<PageId> {
        let picked = teams.iter().filter(|it| is_picked(it));
        picked.map(|it| it.team.id.clone()).collect()
    };
    if own.is_none() && is_synced {
        return (ids(&|_| true), true);
    }
    if let Some(choice) = own.or(last) {
        let picked = match &choice.picked {
            Some(picked) => ids(&|it| picked.iter().any(|team| team.id == it.team.id)),
            None => ids(&|_| true),
        };
        // Some teams can be gone since
        if !picked.is_empty() || choice.without_team {
            return (picked, choice.without_team);
        }
    }
    (ids(&|it| it.is_mine), false)
}

/// What `read` is to read.
struct ToRead {
    scope: SyncScope,
    setup: NotionTickets,
    /// For a sprint: `None` for all its tickets.
    teams: Option<SprintTeams>,
    /// What was read to pick them.
    known: Option<ReadSprint>,
}

async fn read(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    to_read: ToRead,
    on_read: impl Fn(usize) + Send,
) -> Result<ReadTickets> {
    let ToRead {
        scope,
        mut setup,
        teams,
        known,
    } = to_read;
    setup.check()?;
    let _refreshing = state.refreshing().await;
    let (workspace_id, user_id) =
        connection(state)?.ok_or_else(|| refused("Connect Notion first"))?;
    let (page_id, sprints, database, teams, columns) = {
        let db = state.db()?;
        let (page_id, _) = scope_page(&db, &scope)?;
        let sprints = setup::load_sprints(&db)?.map(|sprints| sprints.data_source_id);
        let database = setup::load(&db)?.ok_or_else(no_database)?;
        let teams = match (&scope, teams) {
            (SyncScope::Sprint { id }, Some(mut teams)) => {
                teams.sort();
                let people = sprint_teams::load(&db, id)?.map(|choice| choice.people);
                let choice = TeamChoice {
                    teams,
                    people: people.unwrap_or_default(),
                };
                Some(if choice.teams.are_all() {
                    choice
                } else {
                    choice.with_person(&user_id)
                })
            }
            _ => None,
        };
        let column = teams.as_ref().map(|choice| &choice.teams.column);
        let columns = team_columns_with(&db, column)?;
        (page_id, sprints, database, teams, columns)
    };
    let known = known.filter(|known| {
        let column = teams.as_ref().map(|choice| &choice.teams.column.id);
        known.workspace_id == workspace_id
            && known.page_id == page_id
            && known.setup == setup
            && column.is_none_or(|column| *column == known.column)
    });
    let (tickets, statuses, at) = match known {
        Some(known) => (known.tickets, known.statuses, known.at),
        None => {
            let asked = AskedTickets {
                of: tickets_of(&scope, &page_id, None),
                sprints: sprints.as_ref(),
                teams: &columns,
                needed_team: teams.as_ref().and_then(TeamChoice::needed_column),
            };
            let at = Timestamp::now();
            let read = read_all(
                state,
                notion,
                secrets,
                &workspace_id,
                &setup,
                asked,
                on_read,
            );
            let (tickets, statuses) = read.await?;
            (tickets, statuses, at)
        }
    };
    if connected_workspace_id(state)? != workspace_id {
        return Err(refused("Another workspace was opened meanwhile"));
    }
    let (tickets, others) = match &teams {
        Some(choice) => choice.split(&*state.db()?, tickets)?,
        None => (tickets, Vec::new()),
    };
    let mut pull_requests =
        PullRequests::load(&*state.db()?, tickets.iter().map(|ticket| &ticket.page))?;
    let result = ask_pull_requests(
        notion,
        secrets,
        &workspace_id,
        &setup,
        &tickets,
        &mut pull_requests,
        true,
    );
    answered(state, &workspace_id, result.await)?;
    if connected_workspace_id(state)? != workspace_id {
        return Err(refused("Another workspace was opened meanwhile"));
    }
    let unknown = places_once_synced(&*state.db()?, &scope, teams.as_ref(), at.as_second())?
        .chantiers_to_read(tickets.iter());
    let result = read_unknown(notion, secrets, &workspace_id, &database, &unknown).await;
    let chantiers = answered(state, &workspace_id, result)?;
    if connected_workspace_id(state)? != workspace_id {
        return Err(refused("Another workspace was opened meanwhile"));
    }
    Ok(ReadTickets {
        workspace_id,
        scope,
        page_id,
        setup,
        teams,
        tickets,
        others,
        chantiers,
        statuses,
        pull_requests,
        at,
    })
}

/// What `start` would do with the tickets of `read`, for the user `user_id` in Notion.
fn ready(db: &Connection, read: &ReadTickets, user_id: Option<&str>) -> Result<ReadyTickets> {
    let synced = synced_chantiers(db)?;
    let places = places_once_synced(db, &read.scope, read.teams.as_ref(), read.at.as_second())?;
    let mut places = places.with_read(read.chantiers.clone());
    let mut ready = ReadyTickets {
        count: read.tickets.len() as u32,
        finished: 0,
        mine: 0,
        elsewhere: 0,
        moving: 0,
        new_chantiers: Vec::new(),
        deleted: 0,
        left: Departures::default(),
        linked: linked_tickets(db, read)?,
    };
    for ticket in &read.others {
        let page_id = &ticket.page.page_id;
        if let Known::Live { id, current } = known(db, page_id)? {
            if places.place(ticket, Some(&current))? == Fate::Leaves {
                ready.left.count(is_unused(db, &id, page_id)?);
            }
        }
    }
    for ticket in &read.tickets {
        let page = &ticket.page;
        ready.finished += u32::from(page.is_finished);
        let is_mine = page.people.iter().any(|it| Some(&*it.id) == user_id);
        ready.mine += u32::from(is_mine);
        match known(db, &page.page_id)? {
            Known::Live { current, .. } => {
                let mut pages = page.chantiers.ids.iter();
                let stays = pages.any(|id| synced.get(id) == current.chantier_id.as_ref());
                let is_elsewhere = stays
                    && current.chantier_id.is_some()
                    && matches!(read.scope, SyncScope::Chantier { .. });
                ready.elsewhere += u32::from(is_elsewhere);
                let fate = places.place(ticket, Some(&current))?;
                if let (Fate::Synced { sprint, .. }, Some(from)) = (fate, current.sprint_id) {
                    let is_moving = !matches!(sprint, Move::Stay) && sprint.for_new() != Some(from);
                    ready.moving += u32::from(is_moving);
                }
            }
            Known::DeletedByUser => ready.deleted += 1,
            Known::No => {
                places.place(ticket, None)?;
            }
        }
    }
    let new_chantiers = places.take_added().into_iter();
    ready.new_chantiers = new_chantiers.map(|page| page.title.trim().into()).collect();
    Ok(ready)
}

/// The regular tickets with a link to a page of `read` that has no ticket yet, by page then the oldest first: once for
/// each of the pages that a ticket links to.
fn linked_tickets(db: &Connection, read: &ReadTickets) -> Result<Vec<LinkedTicket>> {
    let mut statement = db.prepare_cached(
        "SELECT DISTINCT tickets.id, title, completed_at IS NOT NULL AS completed, chantier_id
         FROM ticket_links
         JOIN tickets ON tickets.id = ticket_links.ticket_id
         WHERE ticket_links.notion_id = ?1 AND tickets.notion_page_id IS NULL AND tickets.deleted_at IS NULL
         ORDER BY tickets.created_at, tickets.id",
    )?;
    let mut linked = Vec::new();
    // Rather than one query per page, for those without any
    let pages: HashSet<String> = db
        .prepare_cached(
            "SELECT DISTINCT notion_id FROM ticket_links
             JOIN tickets ON tickets.id = ticket_links.ticket_id
             WHERE notion_id IS NOT NULL AND notion_page_id IS NULL AND deleted_at IS NULL",
        )?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    for FetchedTicket { page, .. } in &read.tickets {
        if !pages.contains(page.page_id.as_str()) || !matches!(known(db, &page.page_id)?, Known::No)
        {
            continue;
        }
        let rows = statement.query_map([page.page_id.as_str()], |row| {
            Ok(LinkedTicket {
                id: row.get("id")?,
                title: row.get("title")?,
                completed: row.get("completed")?,
                chantier_id: row.get("chantier_id")?,
                page_id: page.page_id.clone(),
                page_title: page.title.trim().into(),
                is_page_finished: page.is_finished,
            })
        })?;
        for row in rows {
            linked.push(row?);
        }
    }
    Ok(linked)
}

fn start(
    db: &mut Connection,
    read: &ReadTickets,
    picked: &[PickedTicket],
    now: DbTimestamp,
) -> Result<()> {
    let (page_id, was_synced) = scope_page(db, &read.scope)?;
    if page_id != read.page_id {
        return Err(refused("The link to Notion changed: open the window again"));
    }
    // A ticket can link to several of these pages
    let linked: HashSet<PickedTicket> = linked_tickets(db, read)?
        .into_iter()
        .map(|LinkedTicket { id, page_id, .. }| PickedTicket { id, page_id })
        .collect();
    let transaction = db.transaction()?;
    let current = setup::load_tickets(&transaction)?;
    match current {
        None => setup::save_tickets(&transaction, Some(&read.setup), now)?,
        Some(current) if current == read.setup => {}
        Some(_) => {
            return Err(refused(
                "The setup of the tickets changed: open the window again",
            ))
        }
    }
    let (mut ids, mut pages) = (HashSet::new(), HashSet::new());
    for ticket in picked {
        let PickedTicket { id, page_id } = ticket;
        if !linked.contains(ticket) {
            return Err(refused(
                "A ticket to sync was changed: open the window again",
            ));
        }
        if !pages.insert(page_id) {
            return Err(refused("Two tickets can't be synced with the same page"));
        }
        if !ids.insert(id) {
            return Err(refused("A ticket can't be synced with two pages"));
        }
        transaction
            .prepare_cached(
                "UPDATE tickets
                     SET notion_page_id = :page_id, chantier_id = COALESCE(:chantier_id, chantier_id), updated_at = :now,
                         updated_by = NULL
                     WHERE id = :id",
            )?
            .execute(named_params! {
                ":id": id,
                ":page_id": page_id.as_str(),
                // The one of a ticket of a sprint is told by its page
                ":chantier_id": match &read.scope {
                    SyncScope::Chantier { id } => Some(id),
                    SyncScope::Sprint { .. } => None,
                },
                ":now": now,
            })?;
    }
    let places = start_places(&transaction, &read.scope, read.teams.as_ref(), now)?;
    read.pull_requests.save(&transaction)?;
    let mut sync = TicketSync {
        places: places.with_read(read.chantiers.clone()),
        pull_requests: &read.pull_requests,
        now,
    };
    sync.apply(&transaction, &read.others)?;
    sync.apply(&transaction, &read.tickets)?;
    chantiers::delete_empty_added(&transaction, now)?;
    ticket_statuses::save(&transaction, &read.setup, &read.statuses)?;
    save_check(
        &transaction,
        &read.scope,
        &read.page_id,
        &read.setup,
        read.at,
        // Those that left a synced sprint in Notion are still to be asked for, as in a full check
        !was_synced,
    )?;
    sprint_teams::save_check(&transaction, &read.page_id, read.teams.as_ref())?;
    scope_history::note_full_read(&transaction, &read.scope, now)?;
    transaction.commit()?;
    Ok(())
}

/// Notes that the tickets of `scope`, of the page `page_id`, were read at `at` with `setup`: all of them if `is_full`.
pub(super) fn save_check(
    db: &Connection,
    scope: &SyncScope,
    page_id: &PageId,
    setup: &NotionTickets,
    at: Timestamp,
    is_full: bool,
) -> Result<()> {
    db.prepare_cached(&format!(
        "INSERT INTO {} (page_id, checked_at, fully_checked_at, setup)
         VALUES (:page_id, :at, CASE WHEN :is_full THEN :at END, :setup)
         ON CONFLICT (page_id) DO UPDATE
             SET checked_at = excluded.checked_at,
                 fully_checked_at = COALESCE(excluded.fully_checked_at, fully_checked_at),
                 setup = excluded.setup",
        scope.checks()
    ))?
    .execute(named_params! {
        ":page_id": page_id.as_str(),
        ":at": at.as_second(),
        ":is_full": is_full,
        ":setup": serde_json::to_string(setup)?,
    })?;
    Ok(())
}

/// The synced `tickets` of `scope`, whose ID is `?1`, that the user deleted, but for those whose page has another one.
pub(super) fn deleted_by_user(scope: &SyncScope) -> String {
    format!(
        "{} AND notion_page_id IS NOT NULL AND deleted_at IS NOT NULL
         AND NOT EXISTS (
             SELECT 1 FROM tickets AS other
             WHERE other.notion_page_id = tickets.notion_page_id AND other.id <> tickets.id
                 AND (other.deleted_at IS NULL OR (other.created_at, other.id) < (tickets.created_at, tickets.id))
         )",
        scope.has_ticket()
    )
}

fn restore(db: &mut Connection, scope: &SyncScope, now: DbTimestamp) -> Result<usize> {
    let transaction = db.transaction()?;
    let (page_id, is_synced) = scope_page(&transaction, scope)?;
    if !is_synced {
        return Err(refused("These tickets aren't synced"));
    }
    let count = transaction
        .prepare_cached(&format!(
            "UPDATE tickets SET deleted_at = NULL, updated_at = ?2, updated_by = NULL WHERE {}",
            deleted_by_user(scope)
        ))?
        .execute((scope.id(), now))?;
    transaction
        .prepare_cached(&format!(
            "UPDATE {} SET fully_checked_at = NULL WHERE page_id = ?1",
            scope.checks()
        ))?
        .execute([page_id.as_str()])?;
    transaction.commit()?;
    Ok(count)
}

#[cfg(test)]
#[path = "ticket_sync_tests.rs"]
pub(super) mod tests;

#[cfg(test)]
#[path = "sprint_sync_tests.rs"]
pub(super) mod sprint_tests;

#[cfg(test)]
#[path = "sprint_teams_tests.rs"]
pub(super) mod team_tests;
