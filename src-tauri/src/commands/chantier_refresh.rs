//! Keeps the chantiers linked to Notion up to date with their pages, and finds the new ones to suggest. todai only reads
//! Notion.

use std::collections::{HashMap, HashSet};

use jiff::{SignedDuration, Timestamp};
use rusqlite::{named_params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::{
    commands::chantiers::{database_setup, is_finished, mark_seen, ChantierFilters},
    database::models::DbTimestamp,
    errors::{Result, TodaiError},
    integrations::{IntegrationProblem, Provider},
    notion::{
        chantiers::{ChantierAnswer, ChantierPage},
        setup,
        snapshot::{DataSourceInfo, NotionOptionValue},
        Notion,
    },
    secrets::{Keychain, SecretStore},
    state::AppState,
    team::files::{NotionDatabase, NotionName, PageId},
    workspaces,
};

/// How long the values of the pages are shown before asking again for those that changed, in seconds.
pub(super) const QUICK_TTL: i64 = 5 * 60;

/// How long before asking for all of them, in seconds: only this finds the pages that are gone.
pub(super) const FULL_TTL: i64 = 24 * 60 * 60;

/// Notion rounds the time of the last edit to the minute.
const EDIT_TIME_ROUNDING: SignedDuration = SignedDuration::from_mins(1);

/// What a refresh of the chantiers did.
#[derive(Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChantiersRefresh {
    /// Whether Notion was asked, and what it answered was kept: the chantiers are worth listing again then.
    pub is_read: bool,
    /// Why it couldn't be asked (for everything), if so: the last known values are kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<IntegrationProblem>,
}

/// Asks Notion for the pages of the workspace's database that changed since the last time, if it's long enough ago, or
/// for all of them, if that's long enough ago too, or if `force`. Does nothing without a database, or a connection.
#[tauri::command]
pub async fn refresh_chantiers(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    force: bool,
) -> Result<ChantiersRefresh> {
    refresh(&state, &notion, &*keychain, force, Timestamp::now()).await
}

/// Doesn't suggest `page_ids` anymore.
#[tauri::command]
pub async fn dismiss_notion_suggestions(
    state: State<'_, AppState>,
    page_ids: Vec<PageId>,
) -> Result<()> {
    let mut db = state.db()?;
    let transaction = db.transaction()?;
    for page_id in &page_ids {
        mark_seen(&transaction, page_id, Timestamp::now().as_second())?;
    }
    transaction.commit()?;
    Ok(())
}

/// What Notion last told of a database, besides its pages.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LastRead {
    /// The setup that it was read with: once changed, all the pages have to be read again.
    pub setup: NotionDatabase,
    /// In the order of Notion. `None` if the status column isn't there anymore.
    pub statuses: Option<Vec<NotionOptionValue>>,
    /// Its picked columns that are still there, with their current name.
    pub columns: Vec<NotionName>,
}

impl LastRead {
    fn new(setup: &NotionDatabase, schema: &DataSourceInfo) -> Self {
        let name = |id: &str| {
            let columns = schema.columns.iter().map(|it| (&it.property_id, &it.name));
            let others = schema.data_columns.iter();
            columns
                .chain(others.map(|it| (&it.property_id, &it.name)))
                .find(|(property_id, _)| *property_id == id)
                .map(|(id, name)| NotionName {
                    id: id.clone(),
                    name: name.clone(),
                })
        };
        let picked = [
            Some(&setup.status_column),
            setup.type_column.as_ref(),
            setup.lead_column.as_ref(),
            setup.due_column.as_ref(),
            setup.ticket_count_column.as_ref(),
        ];
        let mut columns = schema.columns.iter();
        Self {
            setup: setup.clone(),
            statuses: columns
                .find(|column| column.property_id == setup.status_column.id)
                .map(|column| column.options.clone()),
            columns: picked
                .into_iter()
                .flatten()
                .filter_map(|column| name(&column.id))
                .collect(),
        }
    }
}

/// When a database was last read, and what Notion told of it.
#[derive(Debug, Default)]
pub(crate) struct DatabaseChecks {
    pub checked_at: Option<DbTimestamp>,
    fully_checked_at: Option<DbTimestamp>,
    pub last_read: Option<LastRead>,
}

pub(crate) fn last_checks(db: &Connection, database: &NotionDatabase) -> Result<DatabaseChecks> {
    let known: Option<(_, _, Option<String>)> = db
        .prepare_cached(
            "SELECT checked_at, fully_checked_at, last_read FROM notion_database_state
             WHERE data_source_id = ?1",
        )?
        .query_row([database.data_source_id.as_str()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .optional()?;
    let Some((checked_at, fully_checked_at, last_read)) = known else {
        return Ok(DatabaseChecks::default());
    };
    Ok(DatabaseChecks {
        checked_at,
        fully_checked_at,
        last_read: last_read
            .map(|last_read| serde_json::from_str(&last_read))
            .transpose()?,
    })
}

/// Which pages to ask for.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Check {
    All,
    EditedSince(Timestamp),
}

/// What to ask at `now`, if anything, for pages last read at `checked_at`, and all at once at `fully_checked_at`:
/// everything if `must_read_all`.
pub(super) fn due_check(
    checked_at: Option<DbTimestamp>,
    fully_checked_at: Option<DbTimestamp>,
    now: Timestamp,
    must_read_all: bool,
) -> Result<Option<Check>> {
    let now = now.as_second();
    // Also once the clock went back
    let is_older = |at: i64, ttl: i64| !(0..ttl).contains(&(now - at));
    let (Some(checked_at), Some(fully_checked_at), false) =
        (checked_at, fully_checked_at, must_read_all)
    else {
        return Ok(Some(Check::All));
    };
    if !is_older(checked_at, QUICK_TTL) {
        return Ok(None);
    }
    if is_older(fully_checked_at, FULL_TTL) || checked_at > now {
        return Ok(Some(Check::All));
    }
    let since = Timestamp::from_second(checked_at)?.checked_sub(EDIT_TIME_ROUNDING)?;
    Ok(Some(Check::EditedSince(since)))
}

/// What Notion answered to a check.
struct Answers {
    schema: DataSourceInfo,
    pages: Vec<ChantierPage>,
    /// Linked pages that it doesn't give anymore.
    unavailable: Vec<PageId>,
    /// Whether they are all the pages of the database, as far as Notion tells.
    has_all: bool,
    /// Whether everything had to be asked for, and was, linked pages included.
    asked_all: bool,
    is_full: bool,
}

/// The workspace, and who it's connected to Notion as, if it is.
pub(super) fn connection(state: &AppState) -> Result<Option<(String, String)>> {
    let app_db = state.app_db();
    let id = workspaces::active_id(&app_db)?.ok_or(TodaiError::NoActiveWorkspace)?;
    let workspace = workspaces::get(&app_db, &id)?;
    Ok(workspace.notion_user_id.map(|user_id| (id, user_id)))
}

async fn refresh(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    force: bool,
    now: Timestamp,
) -> Result<ChantiersRefresh> {
    let _refreshing = state.refreshing().await;

    // Locked to read what's known, then to write what Notion said, but not while waiting for it.
    let Some(connected) = connection(state)? else {
        return Ok(ChantiersRefresh::default());
    };
    let (database, check, linked) = {
        let db = state.db()?;
        let Some(database) = setup::load(&db)? else {
            return Ok(ChantiersRefresh::default());
        };
        let checks = last_checks(&db, &database)?;
        let last_read = checks.last_read.as_ref();
        let is_same_setup = last_read.is_some_and(|last_read| last_read.setup == database);
        let must_read_all = force || !is_same_setup;
        let due = due_check(
            checks.checked_at,
            checks.fully_checked_at,
            now,
            must_read_all,
        );
        let Some(check) = due? else {
            return Ok(ChantiersRefresh::default());
        };
        let linked = linked_pages(&db)?;
        (database, check, linked)
    };

    let mut problem = None;
    let asked = ask(notion, secrets, &connected.0, &database, &check, &linked).await;
    let answers = match asked {
        Ok((answers, later)) => {
            problem = later;
            Some(answers)
        }
        Err(error) => {
            log::warn!("Could not refresh the chantiers from Notion: {error}");
            problem.replace(error);
            None
        }
    };
    // Noted for the connection that was asked, even if it's not in use anymore
    let noted = problem.clone().map_or(Ok(()), Err);
    state.note(Provider::Notion, &connected.0, &noted);
    let Some(answers) = answers else {
        return Ok(ChantiersRefresh {
            is_read: false,
            problem,
        });
    };

    if connection(state)?.as_ref() != Some(&connected) {
        log::info!("Dropped the chantiers refreshed for a workspace or account not in use anymore");
        return Ok(ChantiersRefresh::default());
    }
    let mut db = state.db()?;
    if setup::load(&db)?.as_ref() != Some(&database) {
        log::info!("Dropped the chantiers refreshed from a Notion database not in use anymore");
        return Ok(ChantiersRefresh::default());
    }
    save(&mut db, &database, &answers, now.as_second())?;
    Ok(ChantiersRefresh {
        is_read: true,
        problem,
    })
}

/// The pages of the non-deleted chantiers, with whether Notion ever told about them.
fn linked_pages(db: &Connection) -> Result<Vec<(PageId, bool)>> {
    let mut statement = db.prepare_cached(
        "SELECT DISTINCT notion_page_id, chantier_pages.page_id IS NOT NULL
         FROM chantiers
         LEFT JOIN chantier_pages ON chantier_pages.page_id = chantiers.notion_page_id
         WHERE notion_page_id IS NOT NULL AND deleted_at IS NULL
         ORDER BY notion_page_id",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))?;
    let mut pages = Vec::new();
    for row in rows {
        let (page_id, is_known) = row?;
        pages.push((page_id.try_into()?, is_known));
    }
    Ok(pages)
}

/// Asks Notion for the pages of `check`, then for each of the `linked` ones that it didn't give and has to be known: for
/// all of them, or for those that a teammate added. A problem with these comes with what was already answered.
async fn ask(
    notion: &Notion,
    secrets: &impl SecretStore,
    workspace_id: &str,
    database: &NotionDatabase,
    check: &Check,
    linked: &[(PageId, bool)],
) -> std::result::Result<(Answers, Option<IntegrationProblem>), IntegrationProblem> {
    let since = match check {
        Check::All => None,
        Check::EditedSince(since) => Some(*since),
    };
    let found = notion
        .fetch_chantiers(secrets, workspace_id, database, since, |_| {})
        .await?
        .ok_or_else(|| {
            IntegrationProblem::failed("This workspace's Notion token can't read the database")
        })?;
    let is_full = *check == Check::All;
    let mut answers = Answers {
        schema: found.schema,
        pages: found.pages,
        unavailable: Vec::new(),
        has_all: is_full && found.is_complete,
        asked_all: is_full,
        is_full,
    };
    let given: HashSet<PageId> = answers
        .pages
        .iter()
        .map(|page| page.page_id.clone())
        .collect();
    for (page_id, is_known) in linked {
        if given.contains(page_id) || (*is_known && !is_full) {
            continue;
        }
        match notion
            .fetch_chantier(secrets, workspace_id, database, page_id)
            .await
        {
            Ok(ChantierAnswer::Found(page)) => answers.pages.push(*page),
            Ok(
                ChantierAnswer::OtherDatabase | ChantierAnswer::InTrash | ChantierAnswer::NoAccess,
            ) => answers.unavailable.push(page_id.clone()),
            // As it was
            Ok(ChantierAnswer::Unreadable) => {}
            Err(problem) => {
                log::warn!("Could not ask Notion for all the pages of chantiers: {problem}");
                answers.is_full = false;
                return Ok((answers, Some(problem)));
            }
        }
    }
    Ok((answers, None))
}

/// Keeps what Notion `answered` at `now`: the names and the completion in the chantiers, to share with the team, and the
/// rest only here.
fn save(
    db: &mut Connection,
    database: &NotionDatabase,
    answers: &Answers,
    now: DbTimestamp,
) -> Result<()> {
    let transaction = db.transaction()?;
    let last_read = LastRead::new(database, &answers.schema);
    // Its `filters` and `suggests` are the user's
    let filters = database_setup(&transaction)?
        .filter(|setup| setup.suggests && last_read.statuses.is_some())
        .and_then(|setup| setup.filters);
    let known = known_pages(&transaction)?;
    if answers.has_all {
        // Those to suggest are all given again
        transaction
            .prepare_cached(
                "DELETE FROM chantier_pages
                 WHERE data_source_id = ?1
                     AND page_id NOT IN (SELECT notion_page_id FROM chantiers WHERE notion_page_id IS NOT NULL)",
            )?
            .execute([database.data_source_id.as_str()])?;
    }
    for page in &answers.pages {
        match known.get(page.page_id.as_str()) {
            Some(true) => {
                let mut page = page.clone();
                if last_read.statuses.is_none() {
                    page.status = last_status(&transaction, &page.page_id)?;
                }
                save_page(&transaction, database, &page, now)?;
                update_chantiers(&transaction, database, &page, now)?;
            }
            // Of a deleted chantier
            Some(false) => {}
            None if filters.as_ref().is_some_and(|it| it.matches(page)) => {
                save_page(&transaction, database, page, now)?;
            }
            None => {
                transaction
                    .prepare_cached("DELETE FROM chantier_pages WHERE page_id = ?1")?
                    .execute([page.page_id.as_str()])?;
            }
        }
    }
    for page_id in &answers.unavailable {
        // Its last values are kept
        transaction
            .prepare_cached(
                "INSERT INTO chantier_pages (page_id, fetched_at, fetch_error, data_source_id)
                 VALUES (?1, ?2, 'no_access', ?3)
                 ON CONFLICT (page_id) DO UPDATE
                     SET fetched_at = excluded.fetched_at, fetch_error = excluded.fetch_error",
            )?
            .execute((page_id.as_str(), now, database.data_source_id.as_str()))?;
    }
    transaction
        .prepare_cached(
            "INSERT INTO notion_database_state (data_source_id, checked_at, fully_checked_at, last_read)
             VALUES (:id, :now, CASE WHEN :is_full THEN :now END, :last_read)
             ON CONFLICT (data_source_id) DO UPDATE
                 SET checked_at = excluded.checked_at,
                     -- One that stopped before the end is to be started over
                     fully_checked_at = CASE WHEN :asked_all
                         THEN excluded.fully_checked_at ELSE fully_checked_at END,
                     last_read = excluded.last_read",
        )?
        .execute(named_params! {
            ":id": database.data_source_id.as_str(),
            ":now": now,
            ":asked_all": answers.asked_all,
            ":is_full": answers.is_full,
            ":last_read": serde_json::to_string(&last_read)?,
        })?;
    transaction.commit()?;
    Ok(())
}

/// The pages that a chantier has, with whether one isn't deleted.
fn known_pages(db: &Connection) -> Result<HashMap<String, bool>> {
    let mut statement = db.prepare_cached(
        "SELECT notion_page_id, MAX(deleted_at IS NULL) FROM chantiers
         WHERE notion_page_id IS NOT NULL
         GROUP BY notion_page_id",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The last known values of the page `page_id`, if any.
pub(crate) fn snapshot(db: &Connection, page_id: &PageId) -> Result<Option<ChantierPage>> {
    let snapshot: Option<Option<String>> = db
        .prepare_cached("SELECT snapshot FROM chantier_pages WHERE page_id = ?1")?
        .query_row([page_id.as_str()], |row| row.get(0))
        .optional()?;
    let page = snapshot
        .flatten()
        .map(|snapshot| serde_json::from_str(&snapshot));
    Ok(page.transpose()?)
}

fn last_status(db: &Connection, page_id: &PageId) -> Result<Option<NotionOptionValue>> {
    Ok(snapshot(db, page_id)?.and_then(|page| page.status))
}

/// Keeps what Notion told of `page`, of `database`, at `now`.
pub(crate) fn save_page(
    db: &Connection,
    database: &NotionDatabase,
    page: &ChantierPage,
    now: DbTimestamp,
) -> Result<()> {
    db.prepare_cached(
        "INSERT INTO chantier_pages (page_id, snapshot, fetched_at, data_source_id)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (page_id) DO UPDATE
             SET snapshot = excluded.snapshot, fetched_at = excluded.fetched_at, fetch_error = NULL,
                 data_source_id = excluded.data_source_id",
    )?
    .execute((
        page.page_id.as_str(),
        serde_json::to_string(page)?,
        now,
        database.data_source_id.as_str(),
    ))?;
    Ok(())
}

/// Gives the name and the completion of `page` to its chantier, if they changed: to share with the team then, as a
/// change of the user.
fn update_chantiers(
    db: &Connection,
    database: &NotionDatabase,
    page: &ChantierPage,
    now: DbTimestamp,
) -> Result<()> {
    let title = Some(page.title.trim()).filter(|title| !title.is_empty());
    db.prepare_cached(
        "UPDATE chantiers
             SET name = COALESCE(:name, name),
                 completed_at = CASE
                     WHEN :finished IS NULL THEN completed_at
                     WHEN :finished THEN COALESCE(completed_at, :edited_at)
                 END,
                 updated_at = :now,
                 updated_by = NULL
             WHERE notion_page_id = :page_id AND deleted_at IS NULL
                 AND (name <> COALESCE(:name, name)
                     OR (completed_at IS NOT NULL) <> COALESCE(:finished, completed_at IS NOT NULL))",
    )?
    .execute(named_params! {
        ":name": title,
        ":finished": is_finished(database, page),
        ":edited_at": page.last_edited_at.as_second(),
        ":page_id": page.page_id.as_str(),
        ":now": now,
    })?;
    Ok(())
}

/// The new pages of `database` to suggest: as last read, those that match the `filters` and that no chantier has, not
/// even a deleted one, unless a sprint added it and the user didn't dismiss it. The user never saw them.
pub(crate) fn suggestions(
    db: &Connection,
    database: &NotionDatabase,
    filters: &ChantierFilters,
) -> Result<Vec<ChantierPage>> {
    let mut statement = db.prepare_cached(
        "SELECT snapshot FROM chantier_pages
         WHERE data_source_id = ?1 AND snapshot IS NOT NULL
             AND page_id NOT IN (SELECT page_id FROM notion_seen_pages)
             AND page_id NOT IN (
                 SELECT notion_page_id FROM chantiers
                 WHERE notion_page_id IS NOT NULL
                     AND (NOT from_sprint OR deleted_at IS NOT NULL OR dismissed_at IS NOT NULL)
             )",
    )?;
    let rows = statement.query_map([database.data_source_id.as_str()], |row| {
        row.get::<_, String>(0)
    })?;
    let mut pages = Vec::new();
    for row in rows {
        let page: ChantierPage = serde_json::from_str(&row?)?;
        if filters.matches(&page) {
            pages.push(page);
        }
    }
    pages.sort_by(|a, b| (a.created_at, &a.title).cmp(&(b.created_at, &b.title)));
    Ok(pages)
}

#[cfg(test)]
#[path = "chantier_refresh_tests.rs"]
pub(super) mod tests;
