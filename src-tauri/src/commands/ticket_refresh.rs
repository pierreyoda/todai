//! Keeps the synced tickets of a chantier or of a sprint up to date with their pages in Notion, and tells where this
//! stands. todai only reads Notion.

use std::collections::HashSet;

use jiff::Timestamp;
use rusqlite::{named_params, Connection, OptionalExtension};
use serde::Serialize;
use tauri::State;

use crate::{
    commands::{
        chantier_refresh::{connection, due_check, Check},
        chantiers::{self, read_unknown},
        link_statuses::save_item,
        scope_history,
        sprint_teams::{self, TeamChoice},
        sprints::{day_at, today},
        synced_tickets::{
            known, synced_tickets, take_out, Departures, Known, PullRequests, SyncScope, TicketSync,
        },
        ticket_places::{Places, ReadChantiers},
        ticket_statuses,
        ticket_sync::{ask_pull_requests, deleted_by_user, save_check, scope_page, tickets_of},
    },
    database::models::DbTimestamp,
    errors::Result,
    integrations::{IntegrationProblem, Provider},
    links::{
        snapshot::{FetchedItem, ItemResult, LinkSnapshot},
        FetchError, NotionRef,
    },
    models::core::Day,
    notion::{
        chantiers::is_same_source,
        setup,
        tickets::{AskedTickets, FetchedTicket, TicketStatusesInfo, TicketsAnswer},
        Notion,
    },
    secrets::{Keychain, SecretStore},
    state::AppState,
    team::files::{NotionTickets, PageId, SprintTeams},
};

/// Where the synchronization of the tickets of a chantier or of a sprint stands.
#[derive(Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TicketSyncStatus {
    pub is_on: bool,
    /// When its tickets were last read. `None` until then, e.g. when a teammate started it.
    pub checked_at: Option<Timestamp>,
    /// Those that the user deleted: they can be restored.
    pub deleted: u32,
    /// Those that Notion doesn't give anymore: they keep their last values.
    pub unavailable: u32,
    /// For a sprint that ended, its tickets in Notion that are in a later one.
    pub continued: u32,
    /// Whether it's a sprint that ended, and whose tickets were all read since: they're only refreshed if the user asks.
    pub is_over: bool,
    /// For a sprint, those whose tickets it has. `None` if it has them all, as before they were asked for.
    pub teams: Option<SprintTeams>,
    /// For a chantier, the other synced ones where tickets of this one are, by name.
    pub elsewhere: Vec<Elsewhere>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Elsewhere {
    pub chantier_id: String,
    pub name: String,
    pub count: u32,
}

/// What a refresh of the tickets of a chantier or of a sprint did.
#[derive(Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TicketsRefresh {
    /// Whether Notion was asked, and what it answered was kept: the tickets are worth listing again then.
    pub is_read: bool,
    /// Why it couldn't be asked (for everything), if so: the last known values are kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<IntegrationProblem>,
    /// Why the database of the tickets can't be used, if so: the last known values are kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub obstacle: Option<Obstacle>,
    /// The tickets that are in no synced chantier or sprint anymore.
    pub left: Departures,
}

/// Why the database `database` of the tickets can't be used.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Obstacle {
    /// It doesn't have these picked columns anymore.
    MissingColumns {
        database: String,
        columns: Vec<String>,
    },
    /// It has no relation to the database of the sprints anymore.
    NoSprints { database: String },
    /// It doesn't have this column with the teams of the sprint anymore, or the token can't read the teams.
    NoTeams { database: String, column: String },
    /// The token can't read it.
    NoAccess { database: String },
}

/// Tells where the synchronization of the tickets of `scope` stands. Doesn't ask Notion.
#[tauri::command]
pub async fn get_ticket_sync(
    state: State<'_, AppState>,
    scope: SyncScope,
) -> Result<TicketSyncStatus> {
    ticket_sync(&*state.db()?, &scope, &today()?)
}

/// Asks Notion for the tickets of `scope` that changed since the last time, if it's long enough ago,
/// or for all of them, if that's long enough ago too, or if `force`. Does nothing if they aren't synced, or without a
/// connection.
#[tauri::command]
pub async fn refresh_synced_tickets(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    scope: SyncScope,
    force: bool,
) -> Result<TicketsRefresh> {
    let now = Timestamp::now();
    refresh(&state, &notion, &*keychain, &scope, force, now).await
}

fn ticket_sync(db: &Connection, scope: &SyncScope, today: &Day) -> Result<TicketSyncStatus> {
    let synced: Option<(String, Option<DbTimestamp>, Option<DbTimestamp>)> = db
        .prepare_cached(&format!(
            "SELECT notion_page_id, checked_at, fully_checked_at FROM {}
             LEFT JOIN {} ON page_id = notion_page_id
             WHERE id = ?1 AND sync_tickets AND notion_page_id IS NOT NULL AND deleted_at IS NULL",
            scope.table(),
            scope.checks()
        ))?
        .query_row([scope.id()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .optional()?;
    let Some((page_id, checked_at, fully_checked_at)) = synced else {
        return Ok(TicketSyncStatus::default());
    };
    let deleted = db
        .prepare_cached(&format!(
            "SELECT COUNT(*) FROM tickets WHERE {}",
            deleted_by_user(scope)
        ))?
        .query_row([scope.id()], |row| row.get(0))?;
    let unavailable = db
        .prepare_cached(&format!(
            "SELECT COUNT(*) FROM tickets
             WHERE {} AND notion_page_id IS NOT NULL AND deleted_at IS NULL AND EXISTS (
                 SELECT 1 FROM ticket_links
                 WHERE ticket_id = tickets.id AND notion_id = tickets.notion_page_id AND fetch_error IS NOT NULL
             )",
            scope.has_ticket()
        ))?
        .query_row([scope.id()], |row| row.get(0))?;
    let elsewhere = match scope {
        SyncScope::Chantier { id } => elsewhere(db, id, &page_id)?,
        SyncScope::Sprint { .. } => Vec::new(),
    };
    let days = SprintDays::load(db, scope)?;
    let is_over = days
        .as_ref()
        .map(|days| days.is_over(fully_checked_at, today))
        .transpose()?;
    let continued = match days {
        Some(days) if days.end < today.raw => continued(db, scope, &days)?,
        _ => 0,
    };
    Ok(TicketSyncStatus {
        is_on: true,
        checked_at: checked_at.map(Timestamp::from_second).transpose()?,
        deleted,
        unavailable,
        continued,
        is_over: is_over.unwrap_or_default(),
        teams: teams_of(db, scope)?.map(|choice| choice.teams),
        elsewhere,
    })
}

/// Which tickets `scope` has, if it's a sprint that doesn't have them all.
fn teams_of(db: &Connection, scope: &SyncScope) -> Result<Option<TeamChoice>> {
    match scope {
        SyncScope::Chantier { .. } => Ok(None),
        SyncScope::Sprint { id } => sprint_teams::load(db, id),
    }
}

/// How many tickets that Notion has in the sprint `scope` are in a later one.
fn continued(db: &Connection, scope: &SyncScope, days: &SprintDays) -> Result<u32> {
    let count = db
        .prepare_cached(&format!(
            "SELECT COUNT(*) FROM tickets
             WHERE {} AND notion_page_id IS NOT NULL AND deleted_at IS NULL AND sprint_id IN (
                 SELECT id FROM sprints WHERE start_day > ?2 AND id <> ?1 AND deleted_at IS NULL
             )",
            scope.has_ticket()
        ))?
        .query_row([scope.id(), &days.start], |row| row.get(0))?;
    Ok(count)
}

/// The days of a sprint whose tickets are synced: they move because of them, not only because Notion changed.
struct SprintDays {
    start: String,
    end: String,
}

impl SprintDays {
    /// `None` for a chantier.
    fn load(db: &Connection, scope: &SyncScope) -> Result<Option<Self>> {
        let SyncScope::Sprint { id } = scope else {
            return Ok(None);
        };
        let days = db
            .prepare_cached("SELECT start_day, end_day FROM sprints WHERE id = ?1")?
            .query_row([id], |row| {
                Ok(Self {
                    start: row.get(0)?,
                    end: row.get(1)?,
                })
            })
            .optional()?;
        Ok(days)
    }

    /// Whether it ended, and all its tickets were read since.
    fn is_over(&self, fully_checked_at: Option<DbTimestamp>, today: &Day) -> Result<bool> {
        Ok(
            self.end < today.raw
                && read_on(fully_checked_at)?.is_some_and(|day| day.raw > self.end),
        )
    }

    /// Whether it started or ended since all its tickets were read.
    fn is_crossed(&self, fully_checked_at: Option<DbTimestamp>, today: &Day) -> Result<bool> {
        let Some(day) = read_on(fully_checked_at)? else {
            return Ok(true);
        };
        let has_started = day.raw < self.start && self.start <= today.raw;
        let has_ended = day.raw <= self.end && self.end < today.raw;
        Ok(has_started || has_ended)
    }
}

fn read_on(at: Option<DbTimestamp>) -> Result<Option<Day>> {
    at.map(|at| day_at(Timestamp::from_second(at)?)).transpose()
}

/// The other synced chantiers where tickets of the chantier `id`, whose page is `page_id`, are.
fn elsewhere(db: &Connection, id: &str, page_id: &str) -> Result<Vec<Elsewhere>> {
    let elsewhere = db
        .prepare_cached(
            "SELECT chantiers.id AS id, name, COUNT(DISTINCT tickets.id) AS count
             FROM chantiers
             JOIN tickets ON chantier_id = chantiers.id AND tickets.deleted_at IS NULL
             JOIN ticket_links ON ticket_id = tickets.id AND notion_id = tickets.notion_page_id
             JOIN json_each(snapshot, '$.data.relatedPageIds') AS related ON related.value = ?2
             WHERE chantiers.id <> ?1 AND sync_tickets AND chantiers.deleted_at IS NULL
             GROUP BY chantiers.id
             ORDER BY name COLLATE NOCASE, chantiers.id",
        )?
        .query_map([id, page_id], |row| {
            Ok(Elsewhere {
                chantier_id: row.get("id")?,
                name: row.get("name")?,
                count: row.get("count")?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(elsewhere)
}

/// What to ask at `now` about the tickets of `scope`, whose page is `page_id`, if anything: see `due_check`.
/// All those of a sprint are read once it started, then once it ended, or its `teams` changed: after that, only if `force`.
fn due_tickets(
    db: &Connection,
    scope: &SyncScope,
    page_id: &PageId,
    setup: &NotionTickets,
    teams: Option<&TeamChoice>,
    now: Timestamp,
    force: bool,
) -> Result<Option<Check>> {
    let checks: Option<(Option<DbTimestamp>, Option<DbTimestamp>, Option<String>)> = db
        .prepare_cached(&format!(
            "SELECT checked_at, fully_checked_at, setup FROM {} WHERE page_id = ?1",
            scope.checks()
        ))?
        .query_row([page_id.as_str()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .optional()?;
    let (checked_at, fully_checked_at, read_with) = checks.unwrap_or_default();
    let read_with: Option<NotionTickets> = read_with
        .map(|setup| serde_json::from_str(&setup))
        .transpose()?;
    let mut must_read_all = force || read_with.as_ref() != Some(setup);
    if let Some(days) = SprintDays::load(db, scope)? {
        let today = day_at(now)?;
        let is_same = sprint_teams::is_checked(db, page_id, teams)?;
        must_read_all |= !is_same;
        if !force && is_same && days.is_over(fully_checked_at, &today)? {
            return Ok(None);
        }
        must_read_all |= days.is_crossed(fully_checked_at, &today)?;
    }
    due_check(checked_at, fully_checked_at, now, must_read_all)
}

/// What Notion answered to a check.
struct Answers {
    tickets: Vec<FetchedTicket>,
    statuses: TicketStatusesInfo,
    /// Pages that aren't in the database of the tickets anymore, or that are in the trash.
    gone: Vec<(PageId, FetchedItem)>,
    /// Pages that it doesn't give anymore.
    unavailable: Vec<PageId>,
    is_complete: bool,
    /// Why it stopped before the end, if so.
    problem: Option<IntegrationProblem>,
}

pub(super) async fn refresh(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    scope: &SyncScope,
    force: bool,
    now: Timestamp,
) -> Result<TicketsRefresh> {
    let _refreshing = state.refreshing().await;

    // Locked to read what's known, then to write what Notion said, but not while waiting for it.
    let Some(connected) = connection(state)? else {
        return Ok(TicketsRefresh::default());
    };
    let workspace_id = &connected.0;
    let (page_id, setup, teams, check, pages, sprints, columns) = {
        let db = state.db()?;
        // Nothing to ask either for one without a page
        let page_id = match scope_page(&db, scope) {
            Ok((page_id, true)) => page_id,
            _ => return Ok(TicketsRefresh::default()),
        };
        let Some(setup) = setup::load_tickets(&db)? else {
            return Ok(TicketsRefresh::default());
        };
        let teams = teams_of(&db, scope)?;
        let check = due_tickets(&db, scope, &page_id, &setup, teams.as_ref(), now, force)?;
        let Some(mut check) = check else {
            return Ok(TicketsRefresh::default());
        };
        // The sprint has the tickets of the user, whatever its teams
        let with_me = teams
            .clone()
            .filter(|teams| !teams.teams.are_all())
            .map(|teams| teams.with_person(&connected.1));
        let teams = match with_me {
            Some(with_me) if Some(&with_me) != teams.as_ref() => {
                sprint_teams::save(&db, scope.id(), Some(&with_me), now.as_second())?;
                check = Check::All;
                Some(with_me)
            }
            _ => teams,
        };
        let tickets = synced_tickets(&db, scope)?;
        let pages: Vec<PageId> = tickets.into_iter().map(|(_, page_id)| page_id).collect();
        let sprints = setup::load_sprints(&db)?.map(|sprints| sprints.data_source_id);
        let columns = sprint_teams::columns(&db)?;
        (page_id, setup, teams, check, pages, sprints, columns)
    };

    let asked = ask(
        notion,
        secrets,
        workspace_id,
        &setup,
        AskedTickets {
            of: tickets_of(
                scope,
                &page_id,
                match &check {
                    Check::All => None,
                    Check::EditedSince(since) => Some(*since),
                },
            ),
            sprints: sprints.as_ref(),
            teams: &columns,
            needed_team: teams.as_ref().and_then(TeamChoice::needed_column),
        },
        check == Check::All,
        &pages,
    )
    .await;
    // Noted for the connection that was asked, even if it's not in use anymore
    let noted = match &asked {
        Ok(Ok(answers)) => answers.problem.clone().map_or(Ok(()), Err),
        Ok(Err(_)) => Ok(()),
        Err(problem) => Err(problem.clone()),
    };
    state.note(Provider::Notion, workspace_id, &noted);
    if let Err(problem) = &noted {
        log::warn!("Could not refresh synced tickets from Notion: {problem}");
    }
    let mut answers = match asked {
        Ok(Ok(answers)) => answers,
        Ok(Err(obstacle)) => {
            return Ok(TicketsRefresh {
                obstacle: Some(obstacle),
                ..TicketsRefresh::default()
            })
        }
        Err(problem) => {
            return Ok(TicketsRefresh {
                problem: Some(problem),
                ..TicketsRefresh::default()
            })
        }
    };

    let is_in_use =
        || Ok::<_, crate::errors::TodaiError>(connection(state)?.as_ref() == Some(&connected));
    let dropped = || {
        log::info!("Dropped the tickets refreshed for a workspace, account or setup not in use");
        Ok(TicketsRefresh::default())
    };
    if !is_in_use()? {
        return dropped();
    }
    if let Some(teams) = &teams {
        let read = std::mem::take(&mut answers.tickets);
        let (mut taken, others) = teams.split(&*state.db()?, read)?;
        taken.extend(others);
        answers.tickets = taken;
    }
    let mut pull_requests =
        PullRequests::load(&*state.db()?, answers.tickets.iter().map(|it| &it.page))?;
    if answers.problem.is_none() {
        let asked = ask_pull_requests(
            notion,
            secrets,
            workspace_id,
            &setup,
            &answers.tickets,
            &mut pull_requests,
            check == Check::All,
        );
        // The rest is known
        if let Err(problem) = asked.await {
            log::warn!("Could not ask Notion for the pull requests of tickets: {problem}");
            state.note(
                Provider::Notion,
                workspace_id,
                &Err::<(), _>(problem.clone()),
            );
            answers.problem = Some(problem);
        }
        if !is_in_use()? {
            return dropped();
        }
    }

    let today = day_at(now)?;
    let (unknown, database) = {
        let db = state.db()?;
        let places = Places::load(&db, today.clone())?;
        (
            places.chantiers_to_read(answers.tickets.iter()),
            setup::load(&db)?,
        )
    };
    let mut chantiers = ReadChantiers::new();
    if let (Some(database), false, None) = (&database, unknown.is_empty(), &answers.problem) {
        match read_unknown(notion, secrets, workspace_id, database, &unknown).await {
            Ok(read) => chantiers = read,
            // Their tickets stay where they are
            Err(problem) => {
                log::warn!("Could not ask Notion for the chantiers of tickets: {problem}");
                state.note(
                    Provider::Notion,
                    workspace_id,
                    &Err::<(), _>(problem.clone()),
                );
                answers.problem = Some(problem);
            }
        }
        if !is_in_use()? {
            return dropped();
        }
    }

    let mut db = state.db()?;
    let is_same = setup::load_tickets(&db)?.as_ref() == Some(&setup)
        && scope_page(&db, scope).is_ok_and(|it| it == (page_id.clone(), true))
        && teams_of(&db, scope)? == teams;
    if !is_same {
        return dropped();
    }
    let transaction = db.transaction()?;
    pull_requests.save(&transaction)?;
    let mut sync = TicketSync {
        places: Places::load(&transaction, today)?.with_read(chantiers),
        pull_requests: &pull_requests,
        now: now.as_second(),
    };
    let left = save(&transaction, &mut sync, &answers)?;
    let is_full = check == Check::All;
    if answers.is_complete && answers.problem.is_none() {
        if is_full {
            chantiers::delete_empty_added(&transaction, now.as_second())?;
        } else {
            renew(&transaction, scope, now.as_second())?;
        }
    }
    ticket_statuses::save(&transaction, &setup, &answers.statuses)?;
    save_check(&transaction, scope, &page_id, &setup, now, is_full)?;
    sprint_teams::save_check(&transaction, &page_id, teams.as_ref())?;
    if answers.problem.is_some() {
        // To be started over: what wasn't read may have changed before this check
        transaction
            .prepare_cached(&format!(
                "UPDATE {} SET fully_checked_at = NULL WHERE page_id = ?1",
                scope.checks()
            ))?
            .execute([page_id.as_str()])?;
    } else if answers.is_complete && is_full {
        scope_history::note_full_read(&transaction, scope, now.as_second())?;
    }
    transaction.commit()?;
    Ok(TicketsRefresh {
        is_read: true,
        problem: answers.problem,
        obstacle: None,
        left,
    })
}

/// Asks Notion for the tickets `asked`, then, once it gave all of them, for each of the `pages` that it didn't give, if
/// it's a full check. A problem after the first answer comes with what was read.
async fn ask(
    notion: &Notion,
    secrets: &impl SecretStore,
    workspace_id: &str,
    setup: &NotionTickets,
    asked: AskedTickets<'_>,
    is_full: bool,
    pages: &[PageId],
) -> std::result::Result<std::result::Result<Answers, Obstacle>, IntegrationProblem> {
    let database = setup.title.clone();
    let answer = notion
        .fetch_tickets(secrets, workspace_id, setup, asked, |_| {})
        .await?;
    let mut answers = match answer {
        TicketsAnswer::Found {
            tickets,
            statuses,
            is_complete,
            problem,
        } => Answers {
            tickets,
            statuses,
            gone: Vec::new(),
            unavailable: Vec::new(),
            is_complete,
            problem,
        },
        TicketsAnswer::MissingColumns(columns) => {
            return Ok(Err(Obstacle::MissingColumns { database, columns }))
        }
        TicketsAnswer::NoSprints => return Ok(Err(Obstacle::NoSprints { database })),
        TicketsAnswer::NoTeams(column) => return Ok(Err(Obstacle::NoTeams { database, column })),
        TicketsAnswer::NoAccess => return Ok(Err(Obstacle::NoAccess { database })),
    };
    if !is_full || !answers.is_complete || answers.problem.is_some() {
        return Ok(Ok(answers));
    }
    let given: HashSet<PageId> = answers
        .tickets
        .iter()
        .map(|ticket| ticket.page.page_id.clone())
        .collect();
    for page_id in pages.iter().filter(|page_id| !given.contains(*page_id)) {
        let id = page_id.as_str().to_string();
        let result = notion
            .fetch_items(secrets, workspace_id, &[NotionRef { id }], Some(setup))
            .await;
        match result.map(|items| items.into_iter().next()) {
            Ok(Some(ItemResult::Found(item))) => match FetchedTicket::new((*item).clone()) {
                Some(ticket) => answers.tickets.push(ticket),
                None if is_gone(&item, setup) => answers.gone.push((page_id.clone(), *item)),
                None => {}
            },
            Ok(Some(ItemResult::NoAccess)) => answers.unavailable.push(page_id.clone()),
            // As it was
            Ok(_) => {}
            Err(problem) => {
                answers.problem = Some(problem);
                break;
            }
        }
    }
    Ok(Ok(answers))
}

/// Whether the page of `item`, which doesn't have the columns of a ticket, isn't one anymore: rather than one whose
/// columns couldn't be read.
fn is_gone(item: &FetchedItem, setup: &NotionTickets) -> bool {
    let LinkSnapshot::NotionPage(page) = &item.snapshot else {
        return false;
    };
    let source = page.database.as_ref().map(|it| &*it.data_source_id);
    page.in_trash || !source.is_some_and(|id| is_same_source(id, setup.data_source_id.as_str()))
}

/// Keeps what Notion answered, returning the tickets that left.
fn save(db: &Connection, sync: &mut TicketSync<'_>, answers: &Answers) -> Result<Departures> {
    let now = sync.now;
    let mut left = sync.apply(db, &answers.tickets)?;
    for (page_id, item) in &answers.gone {
        if let Known::Live { id, .. } = known(db, page_id)? {
            // Before its link changes, as in `TicketSync::apply`
            left.count(take_out(db, &id, page_id, now)?);
            if let Some(link_id) = page_link(db, &id, page_id)? {
                save_item(db, &link_id, item, now)?;
            }
        }
    }
    for page_id in &answers.unavailable {
        // Its last values are kept
        db.prepare_cached(
            "UPDATE ticket_links SET fetched_at = :now, fetch_error = :error
             WHERE notion_id = :page_id
                 AND ticket_id IN (SELECT id FROM tickets WHERE notion_page_id = :page_id)",
        )?
        .execute(named_params! {
            ":now": now,
            ":error": FetchError::NoAccess.to_db(),
            ":page_id": page_id.as_str(),
        })?;
    }
    Ok(left)
}

fn page_link(db: &Connection, ticket_id: &str, page_id: &PageId) -> Result<Option<String>> {
    Ok(db
        .prepare_cached("SELECT id FROM ticket_links WHERE ticket_id = ?1 AND notion_id = ?2")?
        .query_row([ticket_id, page_id.as_str()], |row| row.get(0))
        .optional()?)
}

/// Notes at `now` that the pages of the synced tickets of `scope` didn't change: they aren't asked for one by one then.
fn renew(db: &Connection, scope: &SyncScope, now: DbTimestamp) -> Result<()> {
    db.prepare_cached(&format!(
        "UPDATE ticket_links SET fetched_at = ?2
         WHERE snapshot IS NOT NULL AND fetch_error IS NULL AND (ticket_id, notion_id) IN (
             SELECT id, notion_page_id FROM tickets
             WHERE {} AND notion_page_id IS NOT NULL AND deleted_at IS NULL
         )",
        scope.has_ticket()
    ))?
    .execute((scope.id(), now))?;
    Ok(())
}

#[cfg(test)]
#[path = "ticket_refresh_tests.rs"]
pub(super) mod tests;

#[cfg(test)]
#[path = "sprint_refresh_tests.rs"]
mod sprint_tests;
