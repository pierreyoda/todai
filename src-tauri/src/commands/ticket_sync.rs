//! The synchronization of the tickets of a chantier from Notion: the setup of their database, its start, and its stop.
//! todai only reads Notion.

use std::{
    collections::{HashMap, HashSet},
    sync::{Mutex, PoisonError},
};

use jiff::Timestamp;
use rusqlite::{named_params, Connection, OptionalExtension};
use serde::Serialize;
use tauri::{ipc::Channel, State};

use crate::{
    commands::{
        chantiers::{answered, no_access, refused},
        notion::connected_workspace_id,
        planning::not_found,
        sprints::today,
        synced_tickets::{
            self, count_stop, known, synced_chantiers, Departures, Known, PullRequests, TicketSync,
        },
        ticket_places::Places,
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

/// Changes the setup of the tickets of the workspace. With another database, the synchronization of all the chantiers
/// stops, as with `stop_ticket_sync`.
#[tauri::command]
pub async fn set_ticket_setup(state: State<'_, AppState>, setup: NotionTickets) -> Result<()> {
    let mut db = state.db()?;
    set_setup(&mut db, setup, Timestamp::now().as_second())
}

/// The tickets of a chantier in Notion, before its synchronization starts.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ReadyTickets {
    pub count: u32,
    pub finished: u32,
    /// Those that are already in another synced chantier: they stay there.
    pub elsewhere: u32,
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

/// What was last read, kept until the user confirms: a chantier can have more than a thousand tickets.
#[derive(Default)]
pub struct LastReadTickets(Mutex<Option<ReadTickets>>);

struct ReadTickets {
    workspace_id: String,
    chantier_id: String,
    page_id: PageId,
    setup: NotionTickets,
    tickets: Vec<FetchedTicket>,
    /// All those that they can have, in the order of Notion.
    statuses: Vec<NotionOptionValue>,
    pull_requests: PullRequests,
    /// When it started.
    at: Timestamp,
}

/// Reads all the tickets of the chantier `chantier_id` in Notion with `setup`, telling `on_read` how many were read, as
/// it goes. Nothing changes until `start_ticket_sync`. Fails if one of them couldn't be read.
#[tauri::command]
pub async fn read_chantier_tickets(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    last_read: State<'_, LastReadTickets>,
    chantier_id: String,
    setup: NotionTickets,
    on_read: Channel<usize>,
) -> Result<ReadyTickets> {
    let read = read(&state, &notion, &*keychain, chantier_id, setup, |count| {
        // The window may be closed meanwhile
        if let Err(error) = on_read.send(count) {
            log::debug!("Could not tell how many tickets were read: {error}");
        }
    })
    .await?;
    let ready = ready(&*state.db()?, &read)?;
    last_read.replace(Some(read));
    Ok(ready)
}

/// Starts to sync the tickets of the chantier `chantier_id`, as `read_chantier_tickets` last read them: all of them are
/// written, or none. The regular tickets `ticket_ids` become those of the pages that they link to.
#[tauri::command]
pub async fn start_ticket_sync(
    state: State<'_, AppState>,
    last_read: State<'_, LastReadTickets>,
    chantier_id: String,
    ticket_ids: Vec<String>,
) -> Result<()> {
    let _refreshing = state.refreshing().await;
    let read = last_read
        .replace(None)
        .filter(|read| read.chantier_id == chantier_id)
        .ok_or_else(|| refused("The tickets were not read: open the window again"))?;
    if connected_workspace_id(&state)? != read.workspace_id {
        return Err(refused("Another workspace was opened meanwhile"));
    }
    let mut db = state.db()?;
    let result = start(&mut db, &read, &ticket_ids, Timestamp::now().as_second());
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
    chantier_id: String,
) -> Result<Departures> {
    count_stop(&*state.db()?, &chantier_id)
}

/// Stops the synchronization of the tickets of the chantier `chantier_id`: those that nobody used are deleted, and the
/// others become regular tickets, still in it.
#[tauri::command]
pub async fn stop_ticket_sync(
    state: State<'_, AppState>,
    chantier_id: String,
) -> Result<Departures> {
    let mut db = state.db()?;
    let transaction = db.transaction()?;
    let now = Timestamp::now().as_second();
    let departures = synced_tickets::stop(&transaction, &chantier_id, now)?;
    transaction.commit()?;
    Ok(departures)
}

/// Restores the synced tickets of the chantier `chantier_id` that the user deleted, returning how many. The next check
/// reads them all, as they may have changed since.
#[tauri::command]
pub async fn restore_synced_tickets(
    state: State<'_, AppState>,
    chantier_id: String,
) -> Result<usize> {
    let mut db = state.db()?;
    restore(&mut db, &chantier_id, Timestamp::now().as_second())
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

/// The page of the chantier `id`, and whether its tickets are synced.
pub(super) fn chantier_page(db: &Connection, id: &str) -> Result<(PageId, bool)> {
    let (page_id, is_synced): (Option<String>, bool) = db
        .prepare_cached(
            "SELECT notion_page_id, sync_tickets FROM chantiers WHERE id = ?1 AND deleted_at IS NULL",
        )?
        .query_row([id], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?
        .ok_or_else(|| not_found("Chantier", id))?;
    let page_id = page_id.ok_or_else(|| refused("This chantier isn't linked to Notion"))?;
    Ok((page_id.try_into()?, is_synced))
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

async fn read(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    chantier_id: String,
    mut setup: NotionTickets,
    on_read: impl Fn(usize) + Send,
) -> Result<ReadTickets> {
    setup.check()?;
    let _refreshing = state.refreshing().await;
    let workspace_id = connected_workspace_id(state)?;
    let (page_id, sprints) = {
        let db = state.db()?;
        let (page_id, _) = chantier_page(&db, &chantier_id)?;
        let sprints = setup::load_sprints(&db)?.map(|sprints| sprints.data_source_id);
        (page_id, sprints)
    };
    let asked = AskedTickets {
        of: TicketsOf::Chantier {
            page_id: &page_id,
            edited_since: None,
        },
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
    Ok(ReadTickets {
        workspace_id,
        chantier_id,
        page_id,
        setup,
        tickets,
        statuses,
        pull_requests,
        at,
    })
}

fn ready(db: &Connection, read: &ReadTickets) -> Result<ReadyTickets> {
    let synced = synced_chantiers(db)?;
    let mut ready = ReadyTickets {
        count: read.tickets.len() as u32,
        finished: 0,
        elsewhere: 0,
        deleted: 0,
        linked: linked_tickets(db, read)?,
    };
    for FetchedTicket { page, .. } in &read.tickets {
        ready.finished += u32::from(page.is_finished);
        match known(db, &page.page_id)? {
            Known::Live { current, .. } => {
                let chantier_id = current.chantier_id;
                let mut pages = page.chantiers.ids.iter();
                let stays = pages.any(|id| synced.get(id) == chantier_id.as_ref());
                ready.elsewhere += u32::from(stays && chantier_id.is_some());
            }
            Known::DeletedByUser => ready.deleted += 1,
            Known::No => {}
        }
    }
    Ok(ready)
}

/// The regular tickets with a link to a page of `read` that has no ticket yet, by page then the oldest first.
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
    ticket_ids: &[String],
    now: DbTimestamp,
) -> Result<()> {
    if chantier_page(db, &read.chantier_id)?.0 != read.page_id {
        return Err(refused("This chantier was linked to another page"));
    }
    let linked: HashMap<String, PageId> = linked_tickets(db, read)?
        .into_iter()
        .map(|ticket| (ticket.id, ticket.page_id))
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
    let mut pages = HashSet::new();
    for id in ticket_ids {
        let page_id = linked
            .get(id)
            .ok_or_else(|| refused("A ticket to sync was changed: open the window again"))?;
        if !pages.insert(page_id) {
            return Err(refused("Two tickets can't be synced with the same page"));
        }
        transaction
            .prepare_cached(
                "UPDATE tickets
                     SET notion_page_id = :page_id, chantier_id = :chantier_id, updated_at = :now, updated_by = NULL
                     WHERE id = :id",
            )?
            .execute(named_params! {
                ":id": id,
                ":page_id": page_id.as_str(),
                ":chantier_id": read.chantier_id,
                ":now": now,
            })?;
    }
    transaction
        .prepare_cached(
            "UPDATE chantiers SET sync_tickets = 1, updated_at = ?2, updated_by = NULL WHERE id = ?1",
        )?
        .execute((&read.chantier_id, now))?;
    read.pull_requests.save(&transaction)?;
    let mut sync = TicketSync {
        places: Places::load(&transaction, today()?)?,
        pull_requests: &read.pull_requests,
        now,
    };
    sync.apply(&transaction, &read.tickets)?;
    ticket_statuses::save(&transaction, &read.setup, &read.statuses)?;
    save_check(&transaction, &read.page_id, &read.setup, read.at, true)?;
    transaction.commit()?;
    Ok(())
}

/// Notes that the tickets of the page `page_id` were read at `at` with `setup`: all of them if `is_full`.
pub(super) fn save_check(
    db: &Connection,
    page_id: &PageId,
    setup: &NotionTickets,
    at: Timestamp,
    is_full: bool,
) -> Result<()> {
    db.prepare_cached(
        "INSERT INTO chantier_ticket_checks (page_id, checked_at, fully_checked_at, setup)
         VALUES (:page_id, :at, CASE WHEN :is_full THEN :at END, :setup)
         ON CONFLICT (page_id) DO UPDATE
             SET checked_at = excluded.checked_at,
                 fully_checked_at = COALESCE(excluded.fully_checked_at, fully_checked_at),
                 setup = excluded.setup",
    )?
    .execute(named_params! {
        ":page_id": page_id.as_str(),
        ":at": at.as_second(),
        ":is_full": is_full,
        ":setup": serde_json::to_string(setup)?,
    })?;
    Ok(())
}

/// The synced `tickets` of the chantier `?1` that the user deleted, but for those whose page has another one.
pub(super) const DELETED_BY_USER: &str = "chantier_id = ?1 AND notion_page_id IS NOT NULL AND deleted_at IS NOT NULL
     AND NOT EXISTS (
         SELECT 1 FROM tickets AS other
         WHERE other.notion_page_id = tickets.notion_page_id AND other.id <> tickets.id
             AND (other.deleted_at IS NULL OR (other.created_at, other.id) < (tickets.created_at, tickets.id))
     )";

fn restore(db: &mut Connection, chantier_id: &str, now: DbTimestamp) -> Result<usize> {
    let transaction = db.transaction()?;
    let (page_id, is_synced) = chantier_page(&transaction, chantier_id)?;
    if !is_synced {
        return Err(refused("The tickets of this chantier aren't synced"));
    }
    let count = transaction
        .prepare_cached(&format!(
            "UPDATE tickets SET deleted_at = NULL, updated_at = ?2, updated_by = NULL WHERE {DELETED_BY_USER}"
        ))?
        .execute((chantier_id, now))?;
    transaction
        .prepare_cached(
            "UPDATE chantier_ticket_checks SET fully_checked_at = NULL WHERE page_id = ?1",
        )?
        .execute([page_id.as_str()])?;
    transaction.commit()?;
    Ok(count)
}

#[cfg(test)]
#[path = "ticket_sync_tests.rs"]
pub(super) mod tests;
