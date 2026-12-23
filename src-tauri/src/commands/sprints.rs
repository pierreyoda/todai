//! Sprints that come from a Notion database: which one, and what the workspace gets from its pages. todai only reads
//! Notion.

use std::collections::{HashMap, HashSet};

use jiff::{tz::TimeZone, Timestamp};
use rusqlite::{named_params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::{
    commands::{
        chantier_refresh::{connection, FULL_TTL, QUICK_TTL},
        chantiers::{answered, refused, UNTITLED},
        link_statuses::save_item,
        notion::connected_workspace_id,
        planning::not_found,
        sprint_teams,
        synced_tickets::{self, synced_sprints, PullRequests, SyncScope, TicketSync},
        ticket_places::Places,
    },
    database::models::DbTimestamp,
    errors::Result,
    integrations::{IntegrationProblem, Provider},
    models::core::Day,
    notion::{
        setup::{self, RelatedDatabase, SprintColumns},
        snapshot::DataSourceInfo,
        sprints::{arriving, SprintDays, SprintPage, SprintsAnswer},
        tickets::{AskedTickets, FetchedTicket, TicketsAnswer, TicketsOf},
        Notion,
    },
    secrets::{Keychain, SecretStore},
    state::AppState,
    team::files::{DataSourceId, ItemId, NotionSprints, NotionTickets, PageId},
};

/// The Notion database of the sprints of a workspace, with what only this workspace knows of it.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SprintsSetup {
    pub database: NotionSprints,
    /// `None` until its pages are read as it's now set.
    pub last_check: Option<SprintsCheck>,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SprintsCheck {
    pub checked_at: Timestamp,
    /// Whether the picked columns were still there: without one of them, the sprints stay as they are.
    pub has_columns: bool,
}

/// What can be picked for the sprints of the workspace.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SprintSetupChoices {
    /// The databases that the chantiers or their tickets have a relation to, those of sprints first. Empty if none has
    /// a date.
    pub databases: Vec<RelatedDatabase>,
    /// The one that `columns` are of. `None` if nothing tells which one is of sprints: the user picks it.
    pub data_source_id: Option<DataSourceId>,
    pub columns: Option<SprintColumns>,
}

/// The databases that can be the one of the sprints, with the columns of `data_source_id`, else of the one in use, else
/// of the one to suggest. Fails if the workspace isn't connected, has no database for its chantiers, or if Notion
/// couldn't be asked.
#[tauri::command]
pub async fn get_sprint_setup_choices(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    data_source_id: Option<DataSourceId>,
) -> Result<SprintSetupChoices> {
    choices(&state, &notion, &*keychain, data_source_id).await
}

/// A sprint that the workspace gets, or already has, from Notion.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FoundSprint {
    pub name: String,
    pub start_day: Day,
    pub end_day: Day,
    #[serde(flatten)]
    pub change: SprintChange,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(
    tag = "change",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SprintChange {
    /// A sprint is created for it.
    New,
    /// The sprint `sprint_name`, only in todai until then, becomes it.
    Linked { sprint_name: String },
    /// The workspace already has it.
    Known,
}

/// What `set_notion_sprints` would give with `setup`, the soonest first: nothing changes until then. Fails if one of the
/// sprints couldn't be read.
#[tauri::command]
pub async fn preview_notion_sprints(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    setup: NotionSprints,
) -> Result<Vec<FoundSprint>> {
    let _refreshing = state.refreshing().await;
    let read = read(&state, &notion, &*keychain, setup).await?;
    let mut db = state.db()?;
    preview(&mut db, &read, &today()?, Timestamp::now().as_second())
}

/// Gets the sprints of the workspace from the database of `setup`, as Notion gives them now. If it used another one, its
/// sprints aren't linked to their pages anymore, as with `stop_notion_sprints`.
#[tauri::command]
pub async fn set_notion_sprints(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    setup: NotionSprints,
) -> Result<()> {
    let _refreshing = state.refreshing().await;
    let today = today()?;
    let read = read(&state, &notion, &*keychain, setup).await?;
    let connected = connection(&state)?;
    let tickets = match &connected {
        Some(connected) => {
            let sprints = &read.setup.data_source_id;
            ask_tickets(
                &state,
                &notion,
                &*keychain,
                connected,
                sprints,
                &read.pages,
                &today,
            )
            .await?
        }
        None => ReadTickets::default(),
    };
    if connection(&state)? != connected {
        return Err(refused("Another workspace was opened meanwhile"));
    }
    let now = Timestamp::now().as_second();
    let mut db = state.db()?;
    set(&mut db, &read, &today, now)?;
    let transaction = db.transaction()?;
    save_tickets(&transaction, &tickets, &today, now)?;
    transaction.commit()?;
    Ok(())
}

/// Stops getting the sprints from Notion: those that nobody used are deleted, and the others stay as they are, without a
/// link to their page.
#[tauri::command]
pub async fn stop_notion_sprints(state: State<'_, AppState>) -> Result<()> {
    let mut db = state.db()?;
    let transaction = db.transaction()?;
    stop(&transaction, Timestamp::now().as_second())?;
    transaction.commit()?;
    Ok(())
}

/// Removes the link of the sprint `id` to its page, which Notion doesn't give anymore: it stays as it is, and the user
/// can then change it.
#[tauri::command]
pub async fn keep_sprint(state: State<'_, AppState>, id: String) -> Result<()> {
    let mut db = state.db()?;
    let transaction = db.transaction()?;
    keep(&transaction, &id, Timestamp::now().as_second())?;
    transaction.commit()?;
    Ok(())
}

/// Why the sprints are to be refreshed, which tells how old the last check can be.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RefreshReason {
    /// The user asked for it.
    Asked,
    /// They're shown.
    Shown,
    /// todai is open: the sprints are needed elsewhere too, e.g. to plan a ticket.
    Daily,
}

/// What a refresh of the sprints did.
#[derive(Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SprintsRefresh {
    /// Whether Notion was asked, and what it answered was kept: the sprints are worth listing again then.
    pub is_read: bool,
    /// Why it couldn't be asked, if so: the sprints stay as they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<IntegrationProblem>,
}

/// Asks Notion for all the sprints of the workspace's database, if it's long enough since the last time for this
/// `reason`, then for the tickets of the user in the current and the next ones, if some tickets are synced. Does nothing without a database, or a connection.
#[tauri::command]
pub async fn refresh_sprints(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    reason: RefreshReason,
) -> Result<SprintsRefresh> {
    let (now, today) = (Timestamp::now(), today()?);
    refresh(&state, &notion, &*keychain, reason, now, &today).await
}

/// The day on this computer.
pub(super) fn today() -> Result<Day> {
    day_at(Timestamp::now())
}

/// The day of `at` on this computer.
pub(super) fn day_at(at: Timestamp) -> Result<Day> {
    let at = at.to_zoned_datetime(TimeZone::system());
    at.date().to_string().try_into()
}

pub(super) fn sprints_setup(db: &Connection) -> Result<Option<SprintsSetup>> {
    let Some(database) = setup::load_sprints(db)? else {
        return Ok(None);
    };
    let last_check = last_check(db, &database)?;
    Ok(Some(SprintsSetup {
        database,
        last_check: last_check
            .map(|(checked_at, has_columns)| -> Result<_> {
                Ok(SprintsCheck {
                    checked_at: Timestamp::from_second(checked_at)?,
                    has_columns,
                })
            })
            .transpose()?,
    }))
}

/// When the pages of `database` were last read, and whether it had its columns: `None` if it was set otherwise.
fn last_check(db: &Connection, database: &NotionSprints) -> Result<Option<(DbTimestamp, bool)>> {
    let known: Option<(DbTimestamp, bool, String)> = db
        .prepare_cached("SELECT checked_at, has_columns, setup FROM notion_sprint_state")?
        .query_row([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .optional()?;
    let Some((checked_at, has_columns, setup)) = known else {
        return Ok(None);
    };
    let setup: NotionSprints = serde_json::from_str(&setup)?;
    Ok((setup == *database).then_some((checked_at, has_columns)))
}

async fn choices(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    data_source_id: Option<DataSourceId>,
) -> Result<SprintSetupChoices> {
    let workspace_id = connected_workspace_id(state)?;
    let (chantiers, tickets, current) = {
        let db = state.db()?;
        let chantiers = setup::load(&db)?.ok_or_else(no_chantiers)?;
        let current = setup::load_sprints(&db)?;
        (chantiers, setup::load_tickets(&db)?, current)
    };
    let schema_of = async |id: &DataSourceId| {
        let result = notion.fresh_schema(secrets, &workspace_id, id.as_str());
        answered(state, &workspace_id, result.await)
    };
    let columns_of = |schema: DataSourceInfo, id: &DataSourceId| {
        let current = current.as_ref().filter(|it| it.data_source_id == *id);
        setup::sprint_columns(schema, current)
    };

    let of_chantiers = schema_of(&chantiers.data_source_id).await?;
    let of_chantiers = of_chantiers.ok_or_else(super::chantiers::no_access)?;
    // The tickets can be the only ones with a relation to the sprints, even if they aren't synced.
    let tickets_id = tickets.map(|it| it.data_source_id).or_else(|| {
        let found = setup::ticket_databases(&of_chantiers, &chantiers);
        let mut named = found
            .into_iter()
            .filter(|it| setup::is_of_tickets(&it.name));
        named.next().map(|it| it.data_source_id)
    });
    let of_tickets = match &tickets_id {
        Some(id) => schema_of(id).await?,
        None => None,
    };
    let schemas: Vec<_> = [Some(&of_chantiers), of_tickets.as_ref()]
        .into_iter()
        .flatten()
        .collect();
    let known: Vec<_> = [Some(&chantiers.data_source_id), tickets_id.as_ref()]
        .into_iter()
        .flatten()
        .collect();
    let databases = setup::sprint_databases(&schemas, &known);

    let in_use = current.as_ref().map(|current| &current.data_source_id);
    if let Some(id) = data_source_id.as_ref().or(in_use) {
        if databases.iter().any(|it| it.data_source_id == *id) {
            let schema = schema_of(id).await?.ok_or_else(no_access)?;
            return Ok(SprintSetupChoices {
                columns: Some(columns_of(schema, id)),
                data_source_id: Some(id.clone()),
                databases,
            });
        }
    }
    // Those of sprints come first: one request, as a rule. Else the titles of the databases may tell more than the
    // names of the relations.
    let mut dated = Vec::new();
    for database in &databases {
        let id = &database.data_source_id;
        let Some(schema) = schema_of(id).await? else {
            continue;
        };
        let columns = columns_of(schema, id);
        if columns.dates.is_empty() {
            continue;
        }
        if setup::is_of_sprints(&database.name) || setup::is_of_sprints(&columns.title) {
            return Ok(SprintSetupChoices {
                data_source_id: Some(id.clone()),
                columns: Some(columns),
                databases,
            });
        }
        dated.push(database.clone());
    }
    Ok(SprintSetupChoices {
        databases: dated,
        data_source_id: None,
        columns: None,
    })
}

fn no_chantiers() -> crate::errors::TodaiError {
    refused("Set the Notion database of your chantiers first")
}

const NO_ACCESS: &str = "This workspace's Notion token can't read the database of the sprints";

fn no_access() -> crate::errors::TodaiError {
    refused(NO_ACCESS)
}

/// All the sprints of a database.
struct ReadSprints {
    setup: NotionSprints,
    pages: Vec<SprintPage>,
}

/// Asks Notion for all the sprints of the database of `setup`, for the user who waits for them.
async fn read(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    setup: NotionSprints,
) -> Result<ReadSprints> {
    setup.check()?;
    let workspace_id = connected_workspace_id(state)?;
    let result = notion.fetch_sprints(secrets, &workspace_id, &setup).await;
    let pages = match answered(state, &workspace_id, result)? {
        SprintsAnswer::Found {
            pages,
            is_complete: true,
        } => pages,
        SprintsAnswer::Found { .. } => {
            return Err(refused("Some of these sprints could not be read in Notion"))
        }
        SprintsAnswer::MissingColumns(names) => {
            return Err(refused(format!(
                "{:?} is no longer a date of the {} database",
                names.join(", "),
                setup.title
            )))
        }
        SprintsAnswer::NoAccess => return Err(no_access()),
    };
    if connected_workspace_id(state)? != workspace_id {
        return Err(refused("Another workspace was opened meanwhile"));
    }
    Ok(ReadSprints { setup, pages })
}

/// What `set` does, then undoes.
fn preview(
    db: &mut Connection,
    read: &ReadSprints,
    today: &Day,
    now: DbTimestamp,
) -> Result<Vec<FoundSprint>> {
    let transaction = db.transaction()?;
    let known = linked_sprints(&transaction)?;
    let own = own_sprints(&transaction)?;
    let changes = apply_setup(&transaction, read, today, now)?;
    transaction.rollback()?;

    let mut found: Vec<FoundSprint> = changes
        .into_iter()
        .map(|(page, days, sprint)| {
            let is_known = known.contains_key(&page.page_id);
            let linked = own.iter().find(|own| Some(&own.id) == sprint.as_ref());
            FoundSprint {
                name: name_of(page).into(),
                start_day: days.start.clone(),
                end_day: days.end.clone(),
                change: match linked {
                    _ if is_known => SprintChange::Known,
                    Some(own) => SprintChange::Linked {
                        sprint_name: own.name.clone(),
                    },
                    None => SprintChange::New,
                },
            }
        })
        .collect();
    found.sort_by(|a, b| {
        (&a.start_day.raw, &a.end_day.raw).cmp(&(&b.start_day.raw, &b.end_day.raw))
    });
    Ok(found)
}

fn set(db: &mut Connection, read: &ReadSprints, today: &Day, now: DbTimestamp) -> Result<()> {
    let transaction = db.transaction()?;
    let count = apply_setup(&transaction, read, today, now)?.len();
    transaction.commit()?;
    log::info!("Got {count} sprints from Notion");
    Ok(())
}

/// Uses the setup of `read`, then its pages. Gives those that the workspace has a sprint for, among the current ones, the
/// next ones, and those of sprints that were only in todai: with the ID of their sprint, if it had one.
fn apply_setup<'a>(
    db: &Connection,
    read: &'a ReadSprints,
    today: &Day,
    now: DbTimestamp,
) -> Result<Vec<(&'a SprintPage, &'a SprintDays, Option<String>)>> {
    if setup::load(db)?.is_none() {
        return Err(no_chantiers());
    }
    let current = setup::load_sprints(db)?;
    if current.is_some_and(|current| current.data_source_id != read.setup.data_source_id) {
        stop(db, now)?;
    }
    setup::save_sprints(db, Some(&read.setup), now)?;
    save_check(db, &read.setup, true, now)?;
    apply(db, &read.pages, true, today, now)
}

/// A sprint of the workspace that isn't deleted.
struct KnownSprint {
    id: String,
    name: String,
    start_day: String,
    end_day: String,
}

/// The sprints that are only in todai, the oldest first.
fn own_sprints(db: &Connection) -> Result<Vec<KnownSprint>> {
    let mut statement = db.prepare_cached(
        "SELECT id, name, start_day, end_day FROM sprints
         WHERE notion_page_id IS NULL AND deleted_at IS NULL
         ORDER BY created_at, id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(KnownSprint {
            id: row.get(0)?,
            name: row.get(1)?,
            start_day: row.get(2)?,
            end_day: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The IDs of the sprints of each Notion page that has some: one, unless a teammate added it too.
fn linked_sprints(db: &Connection) -> Result<HashMap<PageId, Vec<String>>> {
    let mut statement = db.prepare_cached(
        "SELECT notion_page_id, id FROM sprints
         WHERE notion_page_id IS NOT NULL AND deleted_at IS NULL
         ORDER BY created_at, id",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))?;
    let mut linked: HashMap<PageId, Vec<String>> = HashMap::new();
    for row in rows {
        let (page_id, id) = row?;
        linked.entry(page_id.try_into()?).or_default().push(id);
    }
    Ok(linked)
}

/// The name of the sprint of `page`.
fn name_of(page: &SprintPage) -> &str {
    if page.title.is_empty() {
        UNTITLED
    } else {
        &page.title
    }
}

/// Gives the names and the days of `pages` to their sprints, and links the sprints of the same days: to share with the
/// team, as changes of the user. If they're all the pages (`has_all`), also creates the current and the next ones,
/// deletes the sprints that nobody used whose page is gone, and remembers the others. Returns the same as `apply_setup`.
fn apply<'a>(
    db: &Connection,
    pages: &'a [SprintPage],
    has_all: bool,
    today: &Day,
    now: DbTimestamp,
) -> Result<Vec<(&'a SprintPage, &'a SprintDays, Option<String>)>> {
    let mut linked = linked_sprints(db)?;
    let mut own = own_sprints(db)?;
    let arriving: HashSet<&PageId> = arriving(pages, today)
        .into_iter()
        // Without all of them, which ones are next is unknown.
        .filter(|_| has_all)
        .map(|(page, _)| &page.page_id)
        .collect();
    let mut changes = Vec::new();

    db.execute(
        if has_all {
            "DELETE FROM gone_sprint_pages"
        } else {
            "DELETE FROM gone_sprint_pages WHERE page_id IN (SELECT value FROM json_each(?1))"
        },
        rusqlite::params_from_iter((!has_all).then(|| {
            let ids = pages.iter().map(|page| page.page_id.as_str());
            serde_json::Value::from(ids.collect::<Vec<_>>()).to_string()
        })),
    )?;
    for page in pages {
        let is_arriving = arriving.contains(&page.page_id);
        if linked.remove(&page.page_id).is_some() {
            update(db, page, now)?;
            if let Some(days) = page.days.as_ref().filter(|_| is_arriving) {
                changes.push((page, days, None));
            }
            continue;
        }
        let Some(days) = &page.days else {
            continue;
        };
        let id = ItemId::of_notion_page(&page.page_id, page.created_at)?;
        let has_same_days =
            |own: &KnownSprint| own.start_day == days.start.raw && own.end_day == days.end.raw;
        // Else the one it gave before, e.g. until the user stopped
        let same = own.iter().position(has_same_days).or_else(|| {
            let was_of_page = |own: &KnownSprint| own.id == id.as_str();
            own.iter().position(was_of_page).filter(|_| is_arriving)
        });
        if let Some(same) = same {
            let sprint = own.remove(same);
            link(db, &sprint.id, page, now)?;
            update(db, page, now)?;
            changes.push((page, days, Some(sprint.id)));
        } else if is_arriving {
            create(db, &id, page, days, now)?;
            changes.push((page, days, None));
        }
    }
    if has_all {
        for (page_id, ids) in &linked {
            for id in ids {
                if is_unused(db, id, page_id)? {
                    delete(db, id, now)?;
                } else {
                    db.prepare_cached(
                        "INSERT INTO gone_sprint_pages (page_id) VALUES (?1)
                         ON CONFLICT (page_id) DO NOTHING",
                    )?
                    .execute([page_id.as_str()])?;
                }
            }
        }
    }
    Ok(changes)
}

/// Gives the name and the days of `page` to its sprints, if they changed. Those that it doesn't tell stay the last ones.
fn update(db: &Connection, page: &SprintPage, now: DbTimestamp) -> Result<()> {
    let days = page.days.as_ref();
    db.prepare_cached(
        "UPDATE sprints
             SET name = COALESCE(:name, name),
                 start_day = COALESCE(:start_day, start_day),
                 end_day = COALESCE(:end_day, end_day),
                 updated_at = :now,
                 updated_by = NULL
             WHERE notion_page_id = :page_id AND deleted_at IS NULL
                 AND (name <> COALESCE(:name, name)
                     OR start_day <> COALESCE(:start_day, start_day)
                     OR end_day <> COALESCE(:end_day, end_day))",
    )?
    .execute(named_params! {
        ":name": Some(&page.title).filter(|title| !title.is_empty()),
        ":start_day": days.map(|days| &days.start.raw),
        ":end_day": days.map(|days| &days.end.raw),
        ":page_id": page.page_id.as_str(),
        ":now": now,
    })?;
    Ok(())
}

fn link(db: &Connection, id: &str, page: &SprintPage, now: DbTimestamp) -> Result<()> {
    db.prepare_cached(
        "UPDATE sprints SET notion_page_id = :page_id, updated_at = :now, updated_by = NULL WHERE id = :id",
    )?
    .execute(named_params! { ":id": id, ":page_id": page.page_id.as_str(), ":now": now })?;
    Ok(())
}

/// Creates the sprint `id` of `page`, or restores it if it was deleted.
fn create(
    db: &Connection,
    id: &ItemId,
    page: &SprintPage,
    days: &SprintDays,
    now: DbTimestamp,
) -> Result<()> {
    db.prepare_cached(
        "INSERT INTO sprints (id, name, start_day, end_day, notion_page_id, created_at, updated_at)
         VALUES (:id, :name, :start_day, :end_day, :page_id, :created_at, :now)
         ON CONFLICT (id) DO UPDATE
             SET name = excluded.name, start_day = excluded.start_day, end_day = excluded.end_day,
                 notion_page_id = excluded.notion_page_id, deleted_at = NULL, updated_at = :now, updated_by = NULL",
    )?
    .execute(named_params! {
        ":id": id.as_str(),
        ":name": name_of(page),
        ":start_day": days.start.raw,
        ":end_day": days.end.raw,
        ":page_id": page.page_id.as_str(),
        ":created_at": page.created_at.as_second(),
        ":now": now,
    })?;
    Ok(())
}

/// Whether the sprint `id` only has what its page `page_id` tells: todai can delete it, and create it again.
fn is_unused(db: &Connection, id: &str, page_id: &PageId) -> Result<bool> {
    // One that the user created is theirs
    if !ItemId::try_from(id.to_string()).is_ok_and(|id| id.is_of_notion_page(page_id)) {
        return Ok(false);
    }
    let has_nothing = db
        .prepare_cached(
            "SELECT goal IS NULL
                 AND NOT EXISTS (SELECT 1 FROM tickets WHERE sprint_id = sprints.id AND deleted_at IS NULL)
             FROM sprints WHERE id = ?1",
        )?
        .query_row([id], |row| row.get(0))?;
    Ok(has_nothing)
}

/// Deletes the sprint `id`, without its page, which can then come back with another sprint.
fn delete(db: &Connection, id: &str, now: DbTimestamp) -> Result<()> {
    db.prepare_cached(
        "UPDATE sprints
             SET notion_page_id = NULL, sync_tickets = 0, teams = NULL, team_people = NULL, deleted_at = :now, updated_at = :now, updated_by = NULL
             WHERE id = :id",
    )?
    .execute(named_params! { ":id": id, ":now": now })?;
    Ok(())
}

/// Removes the link of all the sprints to their page, and the setup of their database: those that nobody used are
/// deleted. The synchronization of their tickets stops. To call before the chantiers lose their database.
pub(super) fn stop(db: &Connection, now: DbTimestamp) -> Result<()> {
    synced_tickets::stop(db, &synced_sprints(db)?, now)?;
    for (page_id, ids) in linked_sprints(db)? {
        for id in ids {
            if is_unused(db, &id, &page_id)? {
                delete(db, &id, now)?;
            }
        }
    }
    db.prepare_cached(
        "UPDATE sprints
             SET notion_page_id = NULL, updated_at = :now, updated_by = NULL
             WHERE notion_page_id IS NOT NULL",
    )?
    .execute(named_params! { ":now": now })?;
    db.execute_batch(
        "DELETE FROM notion_sprint_state; DELETE FROM gone_sprint_pages; DELETE FROM sprint_refusals;",
    )?;
    setup::save_sprints(db, None, now)
}

/// Whether the values of a sprint come from Notion, as SQL about a row of `sprints`: not once its page is gone, nor
/// without a database, e.g. if a teammate stopped using it while another one got a sprint.
pub(super) const IS_FROM_NOTION: &str = "(
    notion_page_id IS NOT NULL
    AND notion_page_id NOT IN (SELECT page_id FROM gone_sprint_pages)
    AND EXISTS (SELECT 1 FROM notion_database WHERE setup IS NOT NULL AND sprints IS NOT NULL)
)";

fn keep(db: &Connection, id: &str, now: DbTimestamp) -> Result<()> {
    let is_from_notion: bool = db
        .prepare_cached(&format!(
            "SELECT {IS_FROM_NOTION} FROM sprints WHERE id = ?1 AND deleted_at IS NULL"
        ))?
        .query_row([id], |row| row.get(0))
        .optional()?
        .ok_or_else(|| not_found("Sprint", id))?;
    if is_from_notion {
        return Err(refused("This sprint is still in Notion"));
    }
    synced_tickets::stop(db, &[SyncScope::Sprint { id: id.into() }], now)?;
    db.prepare_cached(
        "UPDATE sprints
             SET notion_page_id = NULL, teams = NULL, team_people = NULL, updated_at = :now, updated_by = NULL
             WHERE id = :id",
    )?
    .execute(named_params! { ":id": id, ":now": now })?;
    Ok(())
}

/// The tickets of the user in the current sprints and in the next ones, as Notion gives them.
#[derive(Default)]
struct ReadTickets {
    /// The setup they were read with. `None` if they weren't asked for.
    setup: Option<NotionTickets>,
    tickets: Vec<FetchedTicket>,
    /// Why some of them couldn't be asked for, if so.
    problem: Option<IntegrationProblem>,
}

/// Asks Notion which of the sprints of `pages` the tickets of the user are in: only the current ones and the next ones.
/// A ticket is only read otherwise when its chantier or its day is shown. Does nothing if no ticket is synced.
async fn ask_tickets(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    (workspace_id, user_id): &(String, String),
    sprints: &DataSourceId,
    pages: &[SprintPage],
    today: &Day,
) -> Result<ReadTickets> {
    let Some(setup) = setup::load_tickets(&*state.db()?)? else {
        return Ok(ReadTickets::default());
    };
    let teams = sprint_teams::columns(&*state.db()?)?;
    let page_ids: Vec<PageId> = arriving(pages, today)
        .into_iter()
        .map(|(page, _)| page.page_id.clone())
        .collect();
    let asked = AskedTickets {
        of: TicketsOf::Sprints {
            page_ids: &page_ids,
            user_id,
        },
        sprints: Some(sprints),
        teams: &teams,
        needed_team: None,
    };
    let answer = notion
        .fetch_tickets(secrets, workspace_id, &setup, asked, |_| {})
        .await;
    state.note(Provider::Notion, workspace_id, &answer);
    let (tickets, problem) = match answer {
        Ok(TicketsAnswer::Found {
            tickets, problem, ..
        }) => (tickets, problem),
        // The pages of the chantiers tell it
        Ok(_) => (Vec::new(), None),
        Err(problem) => (Vec::new(), Some(problem)),
    };
    if let Some(problem) = &problem {
        log::warn!("Could not ask Notion for the tickets of the sprints: {problem}");
    }
    Ok(ReadTickets {
        setup: Some(setup),
        tickets,
        problem,
    })
}

/// Gives to the tickets of the workspace what their page tells, and to the links to these pages what they show. Creates
/// no ticket: the pages of their chantiers do.
fn save_tickets(db: &Connection, read: &ReadTickets, today: &Day, now: DbTimestamp) -> Result<()> {
    if read.tickets.is_empty() || setup::load_tickets(db)? != read.setup {
        return Ok(());
    }
    let mut sync = TicketSync {
        places: Places::load(db, today.clone())?,
        pull_requests: &PullRequests::load(db, read.tickets.iter().map(|it| &it.page))?,
        now,
    };
    sync.apply_known(db, &read.tickets)?;
    let mut statement = db.prepare_cached(
        "SELECT ticket_links.id FROM ticket_links
         JOIN tickets ON tickets.id = ticket_id
         WHERE notion_id = ?1 AND notion_page_id IS NOT notion_id AND deleted_at IS NULL",
    )?;
    for ticket in &read.tickets {
        let links = statement
            .query_map([ticket.page.page_id.as_str()], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        for id in links {
            save_item(db, &id, &ticket.item, now)?;
        }
    }
    Ok(())
}

fn save_check(
    db: &Connection,
    setup: &NotionSprints,
    has_columns: bool,
    now: DbTimestamp,
) -> Result<()> {
    db.prepare_cached(
        "INSERT INTO notion_sprint_state (id, checked_at, setup, has_columns) VALUES (1, ?1, ?2, ?3)
         ON CONFLICT (id) DO UPDATE
             SET checked_at = excluded.checked_at, setup = excluded.setup, has_columns = excluded.has_columns",
    )?
    .execute((now, serde_json::to_string(setup)?, has_columns))?;
    Ok(())
}

async fn refresh(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    reason: RefreshReason,
    now: Timestamp,
    today: &Day,
) -> Result<SprintsRefresh> {
    let _refreshing = state.refreshing().await;

    // As for the chantiers: not locked while waiting for Notion
    let Some(connected) = connection(state)? else {
        return Ok(SprintsRefresh::default());
    };
    let now = now.as_second();
    let setup = {
        let db = state.db()?;
        let Some(setup) = setup::load_sprints(&db)? else {
            return Ok(SprintsRefresh::default());
        };
        let ttl = match reason {
            RefreshReason::Asked => None,
            RefreshReason::Shown => Some(QUICK_TTL),
            RefreshReason::Daily => Some(FULL_TTL),
        };
        if let (Some(ttl), Some((checked_at, _))) = (ttl, last_check(&db, &setup)?) {
            // Not once the clock went back
            if (0..ttl).contains(&(now - checked_at)) {
                return Ok(SprintsRefresh::default());
            }
        }
        setup
    };

    let answer = notion.fetch_sprints(secrets, &connected.0, &setup).await;
    let answer = answer.and_then(|answer| match answer {
        SprintsAnswer::NoAccess => Err(IntegrationProblem::failed(NO_ACCESS)),
        answer => Ok(answer),
    });
    // Noted for the connection that was asked, even if it's not in use anymore
    state.note(Provider::Notion, &connected.0, &answer);
    let answer = match answer {
        Ok(answer) => answer,
        Err(problem) => {
            log::warn!("Could not refresh the sprints from Notion: {problem}");
            return Ok(SprintsRefresh {
                is_read: false,
                problem: Some(problem),
            });
        }
    };

    let tickets = match &answer {
        // Without all of them, which ones are next is unknown.
        SprintsAnswer::Found {
            pages,
            is_complete: true,
        } if connection(state)?.as_ref() == Some(&connected) => {
            let sprints = &setup.data_source_id;
            ask_tickets(state, notion, secrets, &connected, sprints, pages, today).await?
        }
        _ => ReadTickets::default(),
    };

    if connection(state)?.as_ref() != Some(&connected) {
        log::info!("Dropped the sprints refreshed for a workspace or account not in use anymore");
        return Ok(SprintsRefresh::default());
    }
    let mut db = state.db()?;
    if setup::load_sprints(&db)?.as_ref() != Some(&setup) {
        log::info!("Dropped the sprints refreshed from a Notion database not in use anymore");
        return Ok(SprintsRefresh::default());
    }
    let transaction = db.transaction()?;
    let has_columns = match &answer {
        SprintsAnswer::Found { pages, is_complete } => {
            apply(&transaction, pages, *is_complete, today, now)?;
            true
        }
        _ => false,
    };
    save_tickets(&transaction, &tickets, today, now)?;
    save_check(&transaction, &setup, has_columns, now)?;
    transaction.commit()?;
    Ok(SprintsRefresh {
        is_read: true,
        problem: tickets.problem,
    })
}

#[cfg(test)]
#[path = "sprints_tests.rs"]
pub(super) mod tests;
