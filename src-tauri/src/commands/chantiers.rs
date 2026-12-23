//! Chantiers that come from a Notion database: which one, and the import of its pages. todai only reads Notion.

use std::collections::HashMap;

use jiff::Timestamp;
use rusqlite::{named_params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::{ipc::Channel, State};
use uuid::Uuid;

use crate::{
    commands::{
        chantier_refresh::{last_checks, save_page, suggestions},
        notion::connected_workspace_id,
        planning::not_found,
        sprints::{self, SprintsSetup},
        synced_tickets::{self, SyncScope},
        ticket_places::ReadChantiers,
    },
    database::models::DbColor,
    errors::{Result, TodaiError},
    integrations::{IntegrationProblem, Provider},
    links,
    notion::{
        chantiers::{ChantierAnswer, ChantierPage, FoundDatabases},
        rules,
        setup::{self, DatabaseColumns},
        snapshot::NotionOptionValue,
        Notion,
    },
    secrets::{Keychain, SecretStore},
    state::AppState,
    team::files::{DataSourceId, ItemId, NotionDatabase, NotionName, NotionTickets, PageId},
};

/// The name of a chantier, or of a sprint, whose page has none.
pub(super) const UNTITLED: &str = "Untitled";

/// The Notion database of a workspace, with what only this workspace knows of it.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseSetup {
    pub database: NotionDatabase,
    /// The one of the tickets, once those of a chantier were synced.
    pub tickets: Option<NotionTickets>,
    /// The one of the sprints, once the user gets them from Notion.
    pub sprints: Option<SprintsSetup>,
    /// The filters of the last import. `None` before the first one.
    pub filters: Option<ChantierFilters>,
    /// Whether to suggest the new pages that match them.
    pub suggests: bool,
    /// What Notion last told of it. `None` until its pages are read.
    pub last_check: Option<DatabaseCheck>,
    /// The new pages to suggest.
    pub suggestions: Vec<ChantierPage>,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseCheck {
    pub checked_at: Timestamp,
    /// In the order of Notion. `None` if the status column isn't there anymore.
    pub statuses: Option<Vec<NotionOptionValue>>,
    /// Its picked columns that are still there, as they're now named.
    pub columns: Vec<NotionName>,
}

/// Which pages the import window shows. The text that the user looks for isn't kept.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChantierFilters {
    /// The IDs of the statuses, `None` being no status. Any if empty.
    pub status_ids: Vec<Option<String>>,
    pub type_id: Option<String>,
    /// The ID of someone in Notion, or `none` for the pages without a lead.
    pub lead_id: Option<String>,
}

impl ChantierFilters {
    /// The `lead_id` of the pages without a lead.
    const NO_LEAD: &str = "none";

    /// Whether `page` is one of those shown: the same as in the import window.
    pub fn matches(&self, page: &ChantierPage) -> bool {
        let status_id = page.status.as_ref().map(|status| &status.id);
        let mut status_ids = self.status_ids.iter();
        let has = |id: &String| page.types.iter().any(|kind| kind.id == *id);
        (self.status_ids.is_empty() || status_ids.any(|id| id.as_ref() == status_id))
            && self.type_id.as_ref().is_none_or(has)
            && match self.lead_id.as_deref() {
                None => true,
                Some(Self::NO_LEAD) => page.leads.is_empty(),
                Some(id) => page.leads.iter().any(|lead| lead.id == id),
            }
    }
}

/// The Notion database of the active workspace, if it has one.
#[tauri::command]
pub async fn get_notion_database(state: State<'_, AppState>) -> Result<Option<DatabaseSetup>> {
    database_setup(&*state.db()?)
}

/// The Notion databases that the workspace's token can read whose title has `text` (any if it's empty), or the one at
/// this address, or that has the page at this address. Fails if it isn't connected, or if Notion couldn't be asked.
#[tauri::command]
pub async fn find_notion_databases(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    text: String,
) -> Result<FoundDatabases> {
    find(&state, &notion, &*keychain, &text).await
}

/// The columns of a Notion database that can tell what of a chantier, with those to suggest. Fails if it isn't
/// connected, Notion couldn't be asked, or its token can't read it.
#[tauri::command]
pub async fn get_notion_database_columns(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    data_source_id: DataSourceId,
) -> Result<DatabaseColumns> {
    columns(&state, &notion, &*keychain, &data_source_id).await
}

/// Uses `database` for the chantiers of the active workspace. If it used another one, its chantiers aren't linked to
/// their pages anymore, as with `stop_notion_database`.
#[tauri::command]
pub async fn set_notion_database(
    state: State<'_, AppState>,
    database: NotionDatabase,
) -> Result<()> {
    let mut db = state.db()?;
    set_database(&mut db, database, Timestamp::now().as_second())
}

/// Stops using a Notion database for the chantiers of the active workspace: they all stay as they are, without a link
/// to their page.
#[tauri::command]
pub async fn stop_notion_database(state: State<'_, AppState>) -> Result<()> {
    let mut db = state.db()?;
    stop_database(&mut db, Timestamp::now().as_second())
}

/// The pages of the workspace's Notion database, to pick from.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NotionChantiers {
    /// In the order of Notion. `None` if the status column isn't there anymore.
    pub statuses: Option<Vec<NotionOptionValue>>,
    /// The oldest first.
    pub pages: Vec<ImportablePage>,
    /// Whether all its pages are there.
    pub is_complete: bool,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ImportablePage {
    pub page: ChantierPage,
    /// Whether a chantier is already linked to it.
    pub is_imported: bool,
    /// A chantier only in todai that has the same name: to suggest to link it rather than to create one.
    pub same_name: Option<NamedChantier>,
    /// How many tickets are of it in Notion, and have no chantier.
    pub matching_tickets: u32,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct NamedChantier {
    pub id: String,
    pub name: String,
}

/// Reads all the pages of the workspace's Notion database, telling `on_read` how many were read, as it goes. Fails if
/// Notion couldn't be asked, or if its token can't read it.
#[tauri::command]
pub async fn list_notion_chantiers(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    on_read: Channel<usize>,
) -> Result<NotionChantiers> {
    list(&state, &notion, &*keychain, |count| {
        // The window may be closed meanwhile
        if let Err(error) = on_read.send(count) {
            log::debug!("Could not tell how many pages were read: {error}");
        }
    })
    .await
}

/// What to import, once picked from `list_notion_chantiers`.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ChantiersImport {
    /// The database that they were read from.
    pub data_source_id: DataSourceId,
    pub picked: Vec<PickedPage>,
    /// The pages that match the filters, picked or not: not to be suggested later.
    pub seen: Vec<PageId>,
    pub filters: ChantierFilters,
    pub suggests: bool,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PickedPage {
    pub page: ChantierPage,
    /// The chantier to link to it, rather than to create one.
    pub link_to: Option<String>,
}

/// Imports the pages picked, all or none of them: each gives a new chantier, unless it's to be linked to another one, or
/// was deleted. It then remembers the filters. Returns how many were imported.
#[tauri::command]
pub async fn import_notion_chantiers(
    state: State<'_, AppState>,
    import: ChantiersImport,
) -> Result<usize> {
    let mut db = state.db()?;
    let count = import_pages(&mut db, &import, Timestamp::now().as_second())?;
    log::info!(
        "Imported {count} chantiers from the Notion database {}",
        import.data_source_id
    );
    Ok(count)
}

/// Links the chantier `id`, only in todai, to the page of the workspace's database at the address `url`: its name and its
/// completion then come from there. Fails if another one has it, or if Notion couldn't be asked.
#[tauri::command]
pub async fn link_chantier(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    id: String,
    url: String,
) -> Result<()> {
    link(&state, &notion, &*keychain, id, &url).await
}

/// Removes the link of the chantier `id` to its Notion page: it stays as it is, and the user can then rename it, and
/// complete it. The synchronization of its tickets stops, as with `stop_ticket_sync`.
#[tauri::command]
pub async fn unlink_chantier(state: State<'_, AppState>, id: String) -> Result<()> {
    let mut db = state.db()?;
    unlink(&mut db, &id, Timestamp::now().as_second())
}

/// Moves the chantiers `ids`, that synced sprints added, to those of the user.
#[tauri::command]
pub async fn keep_added_chantiers(state: State<'_, AppState>, ids: Vec<String>) -> Result<()> {
    let mut db = state.db()?;
    let transaction = db.transaction()?;
    let now = Timestamp::now().as_second();
    for id in &ids {
        keep_added(&transaction, id, now)?;
    }
    transaction.commit()?;
    Ok(())
}

/// Dismisses the chantiers `ids`, that synced sprints added, or brings them back in the lists. They stay the chantiers
/// of their tickets. The team doesn't know, and gets nothing of them meanwhile.
#[tauri::command]
pub async fn dismiss_added_chantiers(
    state: State<'_, AppState>,
    ids: Vec<String>,
    dismissed: bool,
) -> Result<()> {
    let mut db = state.db()?;
    let dismissed_at = dismissed.then(|| Timestamp::now().as_second());
    dismiss_added(&mut db, &ids, dismissed_at)
}

pub(super) fn refused(reason: impl Into<String>) -> TodaiError {
    TodaiError::CommandError(reason.into())
}

/// What Notion answered, noting whether the connection needs the user.
pub(super) fn answered<T>(
    state: &AppState,
    workspace_id: &str,
    result: std::result::Result<T, IntegrationProblem>,
) -> Result<T> {
    state.note(Provider::Notion, workspace_id, &result);
    result.map_err(|problem| refused(format!("Could not ask Notion: {problem}")))
}

pub(super) fn no_access() -> TodaiError {
    refused("This workspace's Notion token can't read this database")
}

pub(super) fn database_setup(db: &Connection) -> Result<Option<DatabaseSetup>> {
    let Some(database) = setup::load(db)? else {
        return Ok(None);
    };
    let known: Option<(Option<String>, bool)> = db
        .prepare_cached(
            "SELECT filters, suggests FROM notion_database_state WHERE data_source_id = ?1",
        )?
        .query_row([database.data_source_id.as_str()], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .optional()?;
    let (filters, suggests) = known.unwrap_or((None, true));
    let filters: Option<ChantierFilters> = filters
        .map(|filters| serde_json::from_str(&filters))
        .transpose()?;
    let checks = last_checks(db, &database)?;
    let last_check = match (checks.checked_at, checks.last_read) {
        (Some(checked_at), Some(last_read)) => Some(DatabaseCheck {
            checked_at: Timestamp::from_second(checked_at)?,
            statuses: last_read.statuses,
            columns: last_read.columns,
        }),
        _ => None,
    };
    let suggestions = match &filters {
        Some(filters) if suggests => suggestions(db, &database, filters)?,
        _ => Vec::new(),
    };
    Ok(Some(DatabaseSetup {
        database,
        tickets: setup::load_tickets(db)?,
        sprints: sprints::sprints_setup(db)?,
        filters,
        suggests,
        last_check,
        suggestions,
    }))
}

async fn find(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    text: &str,
) -> Result<FoundDatabases> {
    let workspace_id = connected_workspace_id(state)?;
    let address = links::parse(text).ok().and_then(|link| link.notion);
    let result = match &address {
        Some(id) => notion.databases_at(secrets, &workspace_id, id).await,
        None => notion.find_databases(secrets, &workspace_id, text).await,
    };
    answered(state, &workspace_id, result)
}

async fn columns(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    data_source_id: &DataSourceId,
) -> Result<DatabaseColumns> {
    let workspace_id = connected_workspace_id(state)?;
    let id = data_source_id.as_str();
    let result = notion.fresh_schema(secrets, &workspace_id, id).await;
    let schema = answered(state, &workspace_id, result)?.ok_or_else(no_access)?;
    let db = state.db()?;
    let current = setup::load(&db)?.filter(|current| current.data_source_id == *data_source_id);
    let rule = rules::set_for(&db, id)?;
    Ok(setup::columns(schema, current.as_ref(), rule.as_ref()))
}

pub(super) fn set_database(
    db: &mut Connection,
    mut database: NotionDatabase,
    now: i64,
) -> Result<()> {
    database.check()?;
    let current = setup::load(db)?;
    // Nothing to share with the team then
    if current.as_ref() == Some(&database) {
        return Ok(());
    }
    let transaction = db.transaction()?;
    if current.is_some_and(|current| current.data_source_id != database.data_source_id) {
        // Their databases were found through the relations of this one.
        unlink_all(&transaction, now)?;
        setup::save_tickets(&transaction, None, now)?;
        sprints::stop(&transaction, now)?;
    }
    setup::save(&transaction, Some(&database), now)?;
    transaction.commit()?;
    Ok(())
}

pub(super) fn stop_database(db: &mut Connection, now: i64) -> Result<()> {
    if setup::load(db)?.is_none() {
        return Ok(());
    }
    let transaction = db.transaction()?;
    unlink_all(&transaction, now)?;
    setup::save_tickets(&transaction, None, now)?;
    sprints::stop(&transaction, now)?;
    setup::save(&transaction, None, now)?;
    transaction.commit()?;
    Ok(())
}

/// Remembers that the user knows of the page `page_id`: it's not to be suggested.
pub(super) fn mark_seen(db: &Connection, page_id: &PageId, now: i64) -> Result<()> {
    db.prepare_cached(
        "INSERT INTO notion_seen_pages (page_id, seen_at) VALUES (?1, ?2)
         ON CONFLICT (page_id) DO NOTHING",
    )?
    .execute((page_id.as_str(), now))?;
    Ok(())
}

/// Whether a chantier whose page is `page` is finished: unknown without a status.
pub(super) fn is_finished(database: &NotionDatabase, page: &ChantierPage) -> Option<bool> {
    page.status.as_ref().map(|status| {
        let mut options = database.finished_options.iter();
        options.any(|option| option.id == status.id)
    })
}

/// Removes the link of all the chantiers to their page, which aren't suggested then. The deleted ones keep it, to be
/// restored by an import. The synchronization of their tickets stops.
fn unlink_all(db: &Connection, now: i64) -> Result<()> {
    synced_tickets::stop_all(db, now)?;
    db.prepare_cached(
        "INSERT INTO notion_seen_pages (page_id, seen_at)
         SELECT DISTINCT notion_page_id, ?1 FROM chantiers
         WHERE notion_page_id IS NOT NULL AND deleted_at IS NULL
         ON CONFLICT (page_id) DO NOTHING",
    )?
    .execute([now])?;
    db.prepare_cached(
        "UPDATE chantiers
             SET notion_page_id = NULL, from_sprint = 0, updated_at = :now, updated_by = NULL
             WHERE notion_page_id IS NOT NULL AND deleted_at IS NULL",
    )?
    .execute(named_params! { ":now": now })?;
    Ok(())
}

async fn list(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    on_read: impl Fn(usize) + Send,
) -> Result<NotionChantiers> {
    let _refreshing = state.refreshing().await;
    let workspace_id = connected_workspace_id(state)?;
    let database = setup::load(&*state.db()?)?
        .ok_or_else(|| refused("This workspace has no Notion database for its chantiers"))?;
    let result = notion
        .fetch_chantiers(secrets, &workspace_id, &database, None, on_read)
        .await;
    let found = answered(state, &workspace_id, result)?.ok_or_else(no_access)?;

    if connected_workspace_id(state)? != workspace_id {
        return Err(refused("Another workspace was opened meanwhile"));
    }
    let db = state.db()?;
    let mut linked = Vec::new();
    let mut unlinked: HashMap<String, Vec<NamedChantier>> = HashMap::new();
    let mut statement = db.prepare_cached(
        // The user can still pick those that a sprint added
        "SELECT id, name, notion_page_id FROM chantiers
         WHERE deleted_at IS NULL AND NOT from_sprint
         ORDER BY created_at DESC, id DESC",
    )?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        match row.get::<_, Option<String>>("notion_page_id")? {
            Some(page_id) => linked.push(page_id),
            None => {
                let (id, name): (_, String) = (row.get("id")?, row.get("name")?);
                let chantiers = unlinked.entry(comparable(&name)).or_default();
                chantiers.push(NamedChantier { id, name });
            }
        }
    }
    let mut statement =
        db.prepare_cached("SELECT page_id, COUNT(*) FROM matching_tickets GROUP BY page_id")?;
    let matching = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<HashMap<String, u32>>>()?;
    let pages = found.pages.into_iter().map(|page| {
        let is_imported = linked.iter().any(|id| id == page.page_id.as_str());
        let same_name = if is_imported {
            None
        } else {
            // For one page only: a chantier can't be linked to two
            let chantiers = unlinked.get_mut(&comparable(&page.title));
            chantiers.and_then(Vec::pop)
        };
        ImportablePage {
            matching_tickets: matching.get(page.page_id.as_str()).copied().unwrap_or(0),
            page,
            is_imported,
            same_name,
        }
    });
    let status_id = &database.status_column.id;
    let mut columns = found.schema.columns.into_iter();
    Ok(NotionChantiers {
        pages: pages.collect(),
        statuses: columns
            .find(|column| column.property_id == *status_id)
            .map(|column| column.options),
        is_complete: found.is_complete,
    })
}

/// `name` as compared with others.
pub(super) fn comparable(name: &str) -> String {
    name.trim().to_lowercase()
}

pub(super) fn import_pages(
    db: &mut Connection,
    import: &ChantiersImport,
    now: i64,
) -> Result<usize> {
    let transaction = db.transaction()?;
    let database = setup::load(&transaction)?
        .filter(|database| database.data_source_id == import.data_source_id)
        .ok_or_else(|| {
            refused("The Notion database of the chantiers changed: open the window again")
        })?;
    let mut count = 0;
    for picked in &import.picked {
        count += usize::from(import_picked(&transaction, &database, picked, now)?);
    }
    let picked = import.picked.iter().map(|picked| &picked.page.page_id);
    for page_id in import.seen.iter().chain(picked) {
        mark_seen(&transaction, page_id, now)?;
    }
    transaction
        .prepare_cached(
            "INSERT INTO notion_database_state (data_source_id, filters, suggests)
             VALUES (?1, ?2, ?3)
             ON CONFLICT (data_source_id) DO UPDATE
                 SET filters = excluded.filters, suggests = excluded.suggests",
        )?
        .execute((
            import.data_source_id.as_str(),
            serde_json::to_string(&import.filters)?,
            import.suggests,
        ))?;
    transaction.commit()?;
    Ok(count)
}

/// Imports a page that the user picked, as `import_page`: its chantier isn't dismissed anymore.
fn import_picked(
    db: &Connection,
    database: &NotionDatabase,
    picked: &PickedPage,
    now: i64,
) -> Result<bool> {
    let is_new = import_page(db, database, picked, now)?;
    if is_new {
        db.prepare_cached(
            "UPDATE chantiers SET dismissed_at = NULL WHERE notion_page_id = ?1 AND deleted_at IS NULL",
        )?
        .execute([picked.page.page_id.as_str()])?;
    }
    Ok(is_new)
}

/// Imports a page, returning whether it wasn't already.
fn import_page(
    db: &Connection,
    database: &NotionDatabase,
    PickedPage { page, link_to }: &PickedPage,
    now: i64,
) -> Result<bool> {
    let page_id = page.page_id.as_str();
    let linked: Option<(String, String, bool)> = db
        .prepare_cached(
            "SELECT id, name, from_sprint FROM chantiers WHERE notion_page_id = ?1 AND deleted_at IS NULL",
        )?
        .query_row([page_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .optional()?;
    let title = Some(page.title.trim()).filter(|title| !title.is_empty());
    // As with another window, or a pull, since the pages were read
    if let Some((id, name, is_added)) = linked {
        match link_to {
            None if is_added => {
                keep_added(db, &id, now)?;
                return Ok(true);
            }
            None => return Ok(false),
            Some(to) if is_added => replace_added(db, &id, to, now)?,
            Some(_) => {
                return Err(refused(format!(
                    "The page {:?} is already linked to the chantier {name:?}",
                    title.unwrap_or(UNTITLED)
                )))
            }
        }
    }

    let finished = is_finished(database, page);
    let edited_at = page.last_edited_at.as_second();
    let target = match link_to {
        Some(id) => Target::Known(id.clone()),
        None => target(db, page)?,
    };
    match target {
        Target::Known(id) => {
            let updated = db
                .prepare_cached(
                    "UPDATE chantiers
                         SET notion_page_id = :page_id,
                             name = COALESCE(:name, name),
                             completed_at = CASE
                                 WHEN :finished IS NULL THEN completed_at
                                 WHEN :finished THEN COALESCE(completed_at, :edited_at)
                             END,
                             deleted_at = NULL,
                             from_sprint = 0,
                             updated_at = :now,
                             updated_by = NULL
                         WHERE id = :id AND CASE
                             WHEN :is_picked THEN deleted_at IS NULL AND notion_page_id IS NULL
                             ELSE deleted_at IS NOT NULL
                         END",
                )?
                .execute(named_params! {
                    ":page_id": page_id,
                    ":name": title,
                    ":finished": finished,
                    ":edited_at": edited_at,
                    ":now": now,
                    ":id": id,
                    ":is_picked": link_to.is_some(),
                })?;
            if updated == 0 {
                return Err(refused(format!(
                    "The chantier to link to the page {:?} was deleted, or is linked to another page",
                    title.unwrap_or(UNTITLED)
                )));
            }
        }
        Target::New(id) => {
            db.prepare_cached(
                "INSERT INTO chantiers (id, name, color, completed_at, notion_page_id, created_at, updated_at)
                 VALUES (:id, :name, :color, :completed_at, :page_id, :now, :now)",
            )?
            .execute(named_params! {
                ":id": id,
                ":name": title.unwrap_or(UNTITLED),
                ":color": color(page.types.first()),
                ":completed_at": finished.unwrap_or(false).then_some(edited_at),
                ":page_id": page_id,
                ":now": now,
            })?;
        }
    }
    db.prepare_cached("UPDATE notion_seen_pages SET unlinked_at = NULL WHERE page_id = ?1")?
        .execute([page_id])?;
    save_page(db, database, page, now)?;
    Ok(true)
}

/// Moves the tickets of the chantier `id`, that a sprint added, to the one of the user `to`, which is to get its page.
fn replace_added(db: &Connection, id: &str, to: &str, now: i64) -> Result<()> {
    db.prepare_cached(
        "UPDATE tickets SET chantier_id = ?2, updated_at = ?3, updated_by = NULL WHERE chantier_id = ?1",
    )?
    .execute((id, to, now))?;
    db.prepare_cached(
        "UPDATE chantiers
             SET notion_page_id = NULL, dismissed_at = NULL, deleted_at = ?2, updated_at = ?2, updated_by = NULL
             WHERE id = ?1",
    )?
    .execute((id, now))?;
    Ok(())
}

/// Adds the chantier of `page`, which the workspace doesn't have, for a ticket of a synced sprint: as an import, but
/// marked. It gets the ID that `ItemId::of_notion_page` gives. One that comes back stays dismissed if it was.
pub(super) fn add_from_sprint(db: &Connection, page: ChantierPage, now: i64) -> Result<()> {
    let Some(database) = setup::load(db)? else {
        return Ok(());
    };
    let page_id = page.page_id.clone();
    let link_to = None;
    if import_page(db, &database, &PickedPage { page, link_to }, now)? {
        db.prepare_cached(
            "UPDATE chantiers SET from_sprint = 1 WHERE notion_page_id = ?1 AND deleted_at IS NULL",
        )?
        .execute([page_id.as_str()])?;
    }
    Ok(())
}

/// Makes the chantier `id`, that a sprint added, one of the user.
pub(super) fn keep_added(db: &Connection, id: &str, now: i64) -> Result<()> {
    db.prepare_cached(
        "UPDATE chantiers
             SET from_sprint = 0, dismissed_at = NULL, updated_at = ?2, updated_by = NULL
             WHERE id = ?1 AND (from_sprint OR dismissed_at IS NOT NULL)",
    )?
    .execute((id, now))?;
    Ok(())
}

/// Dismisses the chantiers `ids` that sprints added, or brings them back without `dismissed_at`. That's no change of
/// the chantiers for the team, so when they were updated stays.
pub(super) fn dismiss_added(
    db: &mut Connection,
    ids: &[String],
    dismissed_at: Option<i64>,
) -> Result<()> {
    let transaction = db.transaction()?;
    for id in ids {
        transaction
            .prepare_cached(
                // One that a teammate made theirs meanwhile isn't of a sprint anymore, but can still be brought back
                "UPDATE chantiers SET dismissed_at = ?2
                     WHERE id = ?1 AND deleted_at IS NULL AND (from_sprint OR ?2 IS NULL)",
            )?
            .execute((id, dismissed_at))?;
    }
    transaction.commit()?;
    Ok(())
}

/// Deletes the chantiers that sprints added and that have no ticket anymore, nor any notes. They lose their page, unlike
/// one that the user deletes: a ticket can bring them back.
pub(super) fn delete_empty_added(db: &Connection, now: i64) -> Result<()> {
    db.prepare_cached(
        "UPDATE chantiers
             SET notion_page_id = NULL, deleted_at = :now, updated_at = :now, updated_by = NULL
             WHERE from_sprint AND deleted_at IS NULL AND description IS NULL
                 AND id NOT IN (SELECT chantier_id FROM tickets WHERE chantier_id IS NOT NULL AND deleted_at IS NULL)",
    )?
    .execute(named_params! { ":now": now })?;
    Ok(())
}

/// Beyond this many chantiers, reading all those of their database asks less of Notion than reading each of them.
const MOST_READ_ALONE: usize = 5;

/// Reads the pages `page_ids` of chantiers that the workspace doesn't have: `None` for those that aren't chantiers, or
/// that the token can't read.
pub(super) async fn read_unknown(
    notion: &Notion,
    secrets: &impl SecretStore,
    workspace_id: &str,
    database: &NotionDatabase,
    page_ids: &[PageId],
) -> std::result::Result<ReadChantiers, IntegrationProblem> {
    if page_ids.len() > MOST_READ_ALONE {
        let found = notion
            .fetch_chantiers(secrets, workspace_id, database, None, |_| {})
            .await?;
        let (mut pages, is_complete): (HashMap<_, _>, _) = match found {
            Some(found) => {
                let pages = found.pages.into_iter();
                let by_id = pages.map(|page| (page.page_id.clone(), page));
                (by_id.collect(), found.is_complete)
            }
            None => (HashMap::new(), true),
        };
        let read = page_ids.iter().filter_map(|id| {
            let page = pages.remove(id);
            // Else it may be one of the others
            (page.is_some() || is_complete).then(|| (id.clone(), page))
        });
        return Ok(read.collect());
    }
    let mut read = ReadChantiers::new();
    for page_id in page_ids {
        let answer = notion
            .fetch_chantier(secrets, workspace_id, database, page_id)
            .await?;
        let page = match answer {
            ChantierAnswer::Found(page) => Some(*page),
            _ => None,
        };
        read.insert(page_id.clone(), page);
    }
    Ok(read)
}

async fn link(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    id: String,
    url: &str,
) -> Result<()> {
    let page_id: PageId = links::parse(url)
        .ok()
        .and_then(|link| link.notion)
        .ok_or_else(|| refused("This isn't the address of a page in Notion"))?
        .id
        .try_into()?;
    let _refreshing = state.refreshing().await;
    let workspace_id = connected_workspace_id(state)?;
    let database = setup::load(&*state.db()?)?
        .ok_or_else(|| refused("This workspace has no Notion database for its chantiers"))?;
    let result = notion
        .fetch_chantier(secrets, &workspace_id, &database, &page_id)
        .await;
    let page = match answered(state, &workspace_id, result)? {
        ChantierAnswer::Found(page) => *page,
        ChantierAnswer::OtherDatabase => {
            return Err(refused(format!(
                "This page isn't in the Notion database {:?}",
                database.title
            )))
        }
        ChantierAnswer::InTrash => return Err(refused("This page is in the trash of Notion")),
        ChantierAnswer::NoAccess => {
            return Err(refused(
                "This workspace's Notion token can't read this page, or it doesn't exist",
            ))
        }
        ChantierAnswer::Unreadable => {
            return Err(refused(
                "Notion answered something unexpected about this page",
            ))
        }
    };

    if connected_workspace_id(state)? != workspace_id {
        return Err(refused("Another workspace was opened meanwhile"));
    }
    let mut db = state.db()?;
    let now = Timestamp::now().as_second();
    let transaction = db.transaction()?;
    if setup::load(&transaction)?.as_ref() != Some(&database) {
        return Err(refused("The Notion database of the chantiers changed"));
    }
    let picked = PickedPage {
        page,
        link_to: Some(id),
    };
    import_picked(&transaction, &database, &picked, now)?;
    mark_seen(&transaction, &page_id, now)?;
    transaction.commit()?;
    Ok(())
}

pub(super) fn unlink(db: &mut Connection, id: &str, now: i64) -> Result<()> {
    let transaction = db.transaction()?;
    let page_id: Option<String> = transaction
        .prepare_cached(
            "SELECT notion_page_id FROM chantiers WHERE id = ?1 AND deleted_at IS NULL",
        )?
        .query_row([id], |row| row.get(0))
        .optional()?
        .ok_or_else(|| not_found("Chantier", id))?;
    let Some(page_id) = page_id else {
        return Ok(());
    };
    mark_seen(&transaction, &PageId::try_from(&*page_id)?, now)?;
    transaction
        .prepare_cached("UPDATE notion_seen_pages SET unlinked_at = ?2 WHERE page_id = ?1")?
        .execute((&page_id, now))?;
    let scope = SyncScope::Chantier { id: id.into() };
    synced_tickets::stop(&transaction, &[scope], now)?;
    transaction
        .prepare_cached(
            "UPDATE chantiers
                 SET notion_page_id = NULL, from_sprint = 0, dismissed_at = NULL, updated_at = :now, updated_by = NULL
                 WHERE id = :id",
        )?
        .execute(named_params! { ":id": id, ":now": now })?;
    transaction.commit()?;
    Ok(())
}

/// The chantier that a page gives.
enum Target {
    /// One of the workspace: deleted, unless the user picked it.
    Known(String),
    New(String),
}

/// The chantier for `page`, which none has: the oldest deleted one that had it, for its tickets to be back in it, else a
/// new one with the ID that teammates also get.
fn target(db: &Connection, page: &ChantierPage) -> Result<Target> {
    let deleted: Option<String> = db
        .prepare_cached(
            "SELECT id FROM chantiers WHERE notion_page_id = ?1 AND deleted_at IS NOT NULL
             ORDER BY created_at, id LIMIT 1",
        )?
        .query_row([page.page_id.as_str()], |row| row.get(0))
        .optional()?;
    if let Some(id) = deleted {
        return Ok(Target::Known(id));
    }
    let id = ItemId::of_notion_page(&page.page_id, page.created_at)?;
    let same_id: Option<bool> = db
        .prepare_cached(
            "SELECT deleted_at IS NOT NULL AND notion_page_id IS NULL FROM chantiers WHERE id = ?1",
        )?
        .query_row([id.as_str()], |row| row.get(0))
        .optional()?;
    Ok(match same_id {
        None => Target::New(id.as_str().into()),
        // Imported from this page, then unlinked, then deleted
        Some(true) => Target::Known(id.as_str().into()),
        // The same, but still there: the user wants another one
        Some(false) => Target::New(Uuid::now_v7().to_string()),
    })
}

/// The color of a new chantier of the type `kind`: one that todai offers, close to the one in Notion.
fn color(kind: Option<&NotionOptionValue>) -> DbColor {
    match kind.map(|kind| kind.color.as_str()) {
        Some("gray") => 0x8D8D86,
        Some("brown") => 0xAD7F58,
        Some("orange") => 0xF76B15,
        Some("yellow") => 0xE8C60C,
        Some("green") => 0x46A758,
        Some("blue") => 0x3E63DD,
        Some("purple") => 0x8E4EC6,
        Some("pink") => 0xE54D9E,
        Some("red") => 0xE5484D,
        _ => 0x5B7083,
    }
}

#[cfg(test)]
#[path = "chantiers_tests.rs"]
pub(super) mod tests;
