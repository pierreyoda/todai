//! What the charts of a sprint or of a chantier are made of: see `openspec/changes/planning-charts/design.md`. It only
//! reads the workspace.

use std::collections::{HashMap, HashSet};

use jiff::{civil::Date, tz::TimeZone, Timestamp};
use rusqlite::{named_params, Connection, OptionalExtension};
use serde::Serialize;
use tauri::State;

use crate::{
    commands::{
        planning::{has_status, not_found, progress_state, state_of, WEIGHT},
        synced_tickets::SyncScope,
        ticket_statuses::{self, TicketStatus},
    },
    errors::Result,
    links::snapshot::LinkSnapshot,
    models::core::ProgressState,
    notion::snapshot::{NotionPageSnapshot, UniqueId},
    state::AppState,
};

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlanningChart {
    /// Since when the changes of its scope are known: what was before is an estimate.
    pub recorded_at: Timestamp,
    /// The statuses of the tickets in Notion, in the order of the user.
    pub statuses: Vec<TicketStatus>,
    /// Those that are in it, then those that left it, as they are now.
    pub tickets: Vec<ChartTicket>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChartTicket {
    pub id: String,
    pub title: String,
    /// Its unique ID in Notion, e.g. `TOD-31`.
    pub notion_id: Option<String>,
    /// Those who have it: by name in Notion, else by GitHub username.
    pub people: Vec<String>,
    pub chantier_id: Option<String>,
    /// Whether it's still in it, and not deleted: the progress is only about those.
    pub is_here: bool,
    pub state: ProgressState,
    /// As in `WeightCount`.
    pub weight: Option<u32>,
    pub is_synced: bool,
    /// Its status in Notion, among those of the chart.
    pub status_id: Option<String>,
    /// When it got the statuses whose column has a date that isn't in the future.
    pub dates: Vec<StatusDate>,
    pub created_at: Timestamp,
    /// In todai.
    pub started_at: Option<Timestamp>,
    /// Only if it's completed, and not cancelled.
    pub completed_at: Option<Timestamp>,
    /// Only if it's almost done or completed: never after its completion.
    pub almost_done_at: Option<Timestamp>,
    /// When it was in it, the first one first.
    pub stays: Vec<Stay>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StatusDate {
    pub status_id: String,
    pub got_at: Timestamp,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Stay {
    /// `None` if it was there before that was recorded.
    pub joined_at: Option<Timestamp>,
    /// `None` while it's there.
    pub left_at: Option<Timestamp>,
}

/// What the charts of the sprint or of the chantier `scope` are made of. Doesn't ask Notion.
#[tauri::command]
pub async fn get_planning_chart(
    state: State<'_, AppState>,
    scope: SyncScope,
) -> Result<PlanningChart> {
    let db = state.db()?;
    planning_chart(&db, &scope, Timestamp::now(), &TimeZone::system())
}

fn planning_chart(
    db: &Connection,
    scope: &SyncScope,
    now: Timestamp,
    time_zone: &TimeZone,
) -> Result<PlanningChart> {
    let (kind, group) = match scope {
        SyncScope::Sprint { .. } => ("Sprint", "sprint_id"),
        SyncScope::Chantier { .. } => ("Chantier", "chantier_id"),
    };
    let recorded_at: i64 = db
        .prepare_cached(&format!(
            "SELECT started_at FROM scope_records
             WHERE kind = ?1 AND group_id = ?2
                 AND EXISTS (SELECT 1 FROM {} WHERE id = ?2 AND deleted_at IS NULL)",
            scope.table()
        ))?
        .query_row([scope.record_kind(), scope.id()], |row| row.get(0))
        .optional()?
        .ok_or_else(|| not_found(kind, scope.id()))?;
    let statuses = ticket_statuses::ticket_statuses(db)?.statuses;
    let mut stays = stays(db, scope)?;
    let left: HashSet<&String> = stays.keys().collect();
    // Tickets are found through `idx_tickets_sprint` or `idx_tickets_chantier`, and by their ID
    let mut statement = db.prepare_cached(&format!(
        "SELECT tickets.*, {WEIGHT} AS weight, {} AS state,
             {group} IS :id AND deleted_at IS NULL AS is_here,
             (SELECT snapshot FROM ticket_links
              WHERE ticket_id = tickets.id AND notion_id = tickets.notion_page_id AND snapshot IS NOT NULL
              LIMIT 1) AS snapshot
         FROM tickets
         WHERE {group} = :id AND deleted_at IS NULL OR id IN (SELECT value FROM json_each(:left))
         ORDER BY is_here DESC, position, id",
        state_of(":told_apart", has_status)
    ))?;
    let rows = statement.query_and_then(
        named_params! {
            ":id": scope.id(),
            ":left": serde_json::to_string(&left)?,
            ":told_apart": ticket_statuses::told_apart(db)?,
        },
        |row| -> Result<ChartTicket> {
            let snapshot: Option<String> = row.get("snapshot")?;
            let page = snapshot.as_deref().and_then(LinkSnapshot::from_db);
            let page = match &page {
                Some(LinkSnapshot::NotionPage(page)) => Some(page),
                _ => None,
            };
            let at = |column: &str| -> Result<Option<Timestamp>> {
                let seconds: Option<i64> = row.get(column)?;
                Ok(seconds.map(Timestamp::from_second).transpose()?)
            };
            let state = progress_state(row.get("state")?);
            let dates = page.map_or_else(Vec::new, |page| dates(page, &statuses, now, time_zone));
            let status = page
                .and_then(|page| page.status.as_ref())
                .and_then(|status| statuses.iter().find(|it| it.option.name == status.name));
            let updated_at = Timestamp::from_second(row.get("updated_at")?)?;
            let completed_at = completed_at(state, status, &dates, at("completed_at")?);
            let assignee: Option<String> = row.get("assignee")?;
            Ok(ChartTicket {
                title: row.get("title")?,
                notion_id: page
                    .and_then(|page| page.unique_id.as_ref())
                    .map(UniqueId::label),
                people: match page {
                    Some(page) => page.assignees.clone(),
                    None => assignee.into_iter().collect(),
                },
                chantier_id: row.get("chantier_id")?,
                is_here: row.get("is_here")?,
                state,
                weight: row.get("weight")?,
                is_synced: row.get::<_, Option<String>>("notion_page_id")?.is_some(),
                status_id: status.map(|status| status.option.id.clone()),
                created_at: Timestamp::from_second(row.get("created_at")?)?,
                started_at: at("started_at")?,
                almost_done_at: almost_done_at(
                    state,
                    &statuses,
                    &dates,
                    completed_at,
                    page.map_or(updated_at, |page| page.last_edited_at),
                ),
                completed_at,
                dates,
                stays: Vec::new(),
                id: row.get("id")?,
            })
        },
    )?;
    let mut tickets = rows.collect::<Result<Vec<_>>>()?;
    drop(statement);
    for ticket in &mut tickets {
        ticket.stays = stays.remove(&ticket.id).unwrap_or_default();
    }
    Ok(PlanningChart {
        recorded_at: Timestamp::from_second(recorded_at)?,
        statuses,
        tickets,
    })
}

/// When each ticket was in `scope`, by its ID.
fn stays(db: &Connection, scope: &SyncScope) -> Result<HashMap<String, Vec<Stay>>> {
    let mut statement = db.prepare_cached(
        "SELECT ticket_id, joined_at, left_at FROM ticket_stays
         WHERE kind = ?1 AND group_id = ?2
         ORDER BY joined_at, left_at IS NULL, left_at",
    )?;
    let mut rows = statement.query([scope.record_kind(), scope.id()])?;
    let mut stays = HashMap::<String, Vec<Stay>>::new();
    while let Some(row) = rows.next()? {
        let at = |index: usize| -> Result<Option<Timestamp>> {
            let seconds: Option<i64> = row.get(index)?;
            Ok(seconds.map(Timestamp::from_second).transpose()?)
        };
        stays.entry(row.get(0)?).or_default().push(Stay {
            joined_at: at(1)?,
            left_at: at(2)?,
        });
    }
    Ok(stays)
}

/// When `page` got each of the `statuses`, as their columns tell. One in the future isn't when it did.
fn dates(
    page: &NotionPageSnapshot,
    statuses: &[TicketStatus],
    now: Timestamp,
    time_zone: &TimeZone,
) -> Vec<StatusDate> {
    let Some(synced) = &page.synced else {
        return Vec::new();
    };
    statuses
        .iter()
        .filter_map(|status| {
            let value = synced.dates.get(status.date_column_id.as_ref()?)?;
            let got_at = moment(value, time_zone).filter(|at| *at <= now)?;
            Some(StatusDate {
                status_id: status.option.id.clone(),
                got_at,
            })
        })
        .collect()
}

/// `value`, from Notion: the start of the day there if it has no time.
fn moment(value: &str, time_zone: &TimeZone) -> Option<Timestamp> {
    if let Ok(at) = value.parse() {
        return Some(at);
    }
    let day: Date = value.parse().ok()?;
    Some(day.to_zoned_datetime(time_zone.clone()).ok()?.timestamp())
}

/// When a ticket was completed, for the charts: as its finished `status` tells, else as todai has it.
///
/// Unlike `tickets.completed_at`, which the team shares, it depends on the columns that the user picked.
fn completed_at(
    state: ProgressState,
    status: Option<&TicketStatus>,
    dates: &[StatusDate],
    in_todai: Option<Timestamp>,
) -> Option<Timestamp> {
    if state != ProgressState::Completed {
        return None;
    }
    let status = status.filter(|status| status.is_finished);
    let date =
        status.and_then(|status| dates.iter().find(|date| date.status_id == status.option.id));
    date.map(|date| date.got_at).or(in_todai)
}

/// When a ticket that is now almost done, or `completed_at` then, was first almost done.
fn almost_done_at(
    state: ProgressState,
    statuses: &[TicketStatus],
    dates: &[StatusDate],
    completed_at: Option<Timestamp>,
    last_edited_at: Timestamp,
) -> Option<Timestamp> {
    let is_almost_done = |id: &String| {
        statuses
            .iter()
            .any(|status| status.is_almost_done && status.option.id == *id)
    };
    let first = dates
        .iter()
        .filter(|date| is_almost_done(&date.status_id))
        .map(|date| date.got_at)
        .min();
    match state {
        ProgressState::Completed => first.into_iter().chain(completed_at).min(),
        ProgressState::AlmostDone => Some(first.unwrap_or(last_edited_at)),
        _ => None,
    }
}

#[cfg(test)]
#[path = "planning_chart_tests.rs"]
mod tests;
