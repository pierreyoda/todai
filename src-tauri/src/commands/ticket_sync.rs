//! The synchronization of the tickets of a chantier from Notion: the setup of their database, its start, and its stop.
//! todai only reads Notion.

use std::{
    collections::HashSet,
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
        sprints::{today, IS_FROM_NOTION},
        synced_tickets::{
            self, count_stop, known, synced_chantiers, Known, PullRequests, SyncScope, SyncStop,
            TicketSync,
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
        snapshot::NotionOptionValue,
        tickets::{AskedTickets, FetchedTicket, TicketsAnswer, TicketsOf},
        Notion,
    },
    secrets::{Keychain, SecretStore},
    state::AppState,
    team::files::{DataSourceId, NotionTickets, PageId},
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
    /// The regular tickets with a link to one of these pages.
    pub linked: Vec<LinkedTicket>,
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
    tickets: Vec<FetchedTicket>,
    /// Those that the workspace doesn't have, for the tickets of a sprint.
    chantiers: ReadChantiers,
    /// All those that they can have, in the order of Notion.
    statuses: Vec<NotionOptionValue>,
    pull_requests: PullRequests,
    /// When it started.
    at: Timestamp,
}

/// Reads all the tickets of `scope` in Notion with `setup`, telling `on_read` how many were read, as
/// it goes. Nothing changes until `start_ticket_sync`. Fails if one of them couldn't be read.
#[tauri::command]
pub async fn read_tickets_to_sync(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    last_read: State<'_, LastReadTickets>,
    scope: SyncScope,
    setup: NotionTickets,
    on_read: Channel<usize>,
) -> Result<ReadyTickets> {
    let read = read(&state, &notion, &*keychain, scope, setup, |count| {
        // The window may be closed meanwhile
        if let Err(error) = on_read.send(count) {
            log::debug!("Could not tell how many tickets were read: {error}");
        }
    })
    .await?;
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
        Ok(()) => log::info!("Started to sync {} tickets from Notion", read.tickets.len()),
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
fn places_once_synced(db: &Connection, scope: &SyncScope, now: DbTimestamp) -> Result<Places> {
    // Dropped, so rolled back
    let transaction = db.unchecked_transaction()?;
    start_places(&transaction, scope, now)
}

/// Turns on the synchronization of `scope`, and tells where its tickets go.
fn start_places(db: &Connection, scope: &SyncScope, now: DbTimestamp) -> Result<Places> {
    scope.turn_on(db, now)?;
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

async fn read(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    scope: SyncScope,
    mut setup: NotionTickets,
    on_read: impl Fn(usize) + Send,
) -> Result<ReadTickets> {
    setup.check()?;
    let _refreshing = state.refreshing().await;
    let workspace_id = connected_workspace_id(state)?;
    let (page_id, sprints, database) = {
        let db = state.db()?;
        let (page_id, _) = scope_page(&db, &scope)?;
        let sprints = setup::load_sprints(&db)?.map(|sprints| sprints.data_source_id);
        (page_id, sprints, setup::load(&db)?.ok_or_else(no_database)?)
    };
    let asked = AskedTickets {
        of: tickets_of(&scope, &page_id, None),
        sprints: sprints.as_ref(),
    };
    let at = Timestamp::now();
    let result = notion
        .fetch_tickets(secrets, &workspace_id, &setup, asked, on_read)
        .await
        .and_then(|answer| match answer {
            TicketsAnswer::Found {
                problem: Some(problem),
                ..
            } => Err(problem),
            answer => Ok(answer),
        });
    let (tickets, statuses) = match answered(state, &workspace_id, result)? {
        TicketsAnswer::Found {
            tickets,
            statuses,
            is_complete: true,
            ..
        } => (tickets, statuses),
        TicketsAnswer::Found { .. } => {
            return Err(refused("Some of these tickets could not be read in Notion"))
        }
        TicketsAnswer::MissingColumns(names) => {
            return Err(refused(format!(
                "{:?} is no longer in the {} database",
                names.join(", "),
                setup.title
            )))
        }
        TicketsAnswer::NoSprints => {
            return Err(refused(format!(
                "The {} database has no relation to your sprints",
                setup.title
            )))
        }
        TicketsAnswer::NoAccess => return Err(no_access()),
    };
    if connected_workspace_id(state)? != workspace_id {
        return Err(refused("Another workspace was opened meanwhile"));
    }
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
    let unknown = places_once_synced(&*state.db()?, &scope, at.as_second())?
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
        tickets,
        chantiers,
        statuses,
        pull_requests,
        at,
    })
}

/// What `start` would do with the tickets of `read`, for the user `user_id` in Notion.
fn ready(db: &Connection, read: &ReadTickets, user_id: Option<&str>) -> Result<ReadyTickets> {
    let synced = synced_chantiers(db)?;
    let mut places =
        places_once_synced(db, &read.scope, read.at.as_second())?.with_read(read.chantiers.clone());
    let mut ready = ReadyTickets {
        count: read.tickets.len() as u32,
        finished: 0,
        mine: 0,
        elsewhere: 0,
        moving: 0,
        new_chantiers: Vec::new(),
        deleted: 0,
        linked: linked_tickets(db, read)?,
    };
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
    if scope_page(db, &read.scope)?.0 != read.page_id {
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
    let places = start_places(&transaction, &read.scope, now)?;
    read.pull_requests.save(&transaction)?;
    let mut sync = TicketSync {
        places: places.with_read(read.chantiers.clone()),
        pull_requests: &read.pull_requests,
        now,
    };
    sync.apply(&transaction, &read.tickets)?;
    chantiers::delete_empty_added(&transaction, now)?;
    ticket_statuses::save(&transaction, &read.setup, &read.statuses)?;
    save_check(
        &transaction,
        &read.scope,
        &read.page_id,
        &read.setup,
        read.at,
        true,
    )?;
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
