//! The sprint of the synced tickets, as the bulk edit changes it in Notion: which ones a ticket is in, which ones replace
//! them, and whether it stays in todai.

use std::collections::HashSet;

use jiff::Timestamp;
use rusqlite::{named_params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::{
    commands::{
        chantier_refresh::connection,
        chantiers::{answered, refused},
        sprint_teams::TeamChoice,
        sprints::day_at,
    },
    errors::Result,
    models::core::Day,
    notion::{setup, tickets::SprintChange, Notion},
    secrets::{Keychain, SecretStore},
    state::AppState,
    team::files::{DataSourceId, PageId},
};

/// How the tickets are related to the sprints in Notion.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SprintColumn {
    /// Whether a ticket can only be in one sprint.
    pub is_single: bool,
}

/// Which sprint to put a ticket in. The sprints are given by their ID in todai.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SprintEdit {
    /// Those that the user saw it in, but the ended ones that it stays in.
    pub expected: Vec<String>,
    /// `None` for none.
    pub sprint_id: Option<String>,
    /// As `SprintColumn` told.
    pub is_single: bool,
}

/// A `SprintEdit`, with the pages of its sprints.
#[derive(Debug)]
pub(super) struct ResolvedSprint {
    source: DataSourceId,
    open: Vec<PageId>,
    expected: Vec<PageId>,
    to: Option<PageId>,
    is_single: bool,
}

/// What changing the sprint of a ticket does, as far as its last refresh tells.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SprintPreview {
    pub ticket_id: String,
    /// The IDs of its sprints that ended, the soonest first: it stays in them.
    pub ended: Vec<String>,
    /// Those of its other sprints, with the new one if it's already in it: they're replaced.
    pub open: Vec<String>,
    /// Whether nothing may keep it in todai once in the new sprint.
    pub can_leave: bool,
}

/// How the tickets of the active workspace are related to its sprints. `None` if they aren't, or by several columns: their
/// sprint can't be changed.
#[tauri::command]
pub async fn get_sprint_column(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
) -> Result<Option<SprintColumn>> {
    sprint_column(&state, &notion, &*keychain).await
}

/// What putting the tickets `ticket_ids` in the sprint `sprint_id` does, or in none: without those that it isn't known for.
/// Doesn't ask Notion.
#[tauri::command]
pub async fn preview_sprint_change(
    state: State<'_, AppState>,
    ticket_ids: Vec<String>,
    sprint_id: Option<String>,
    is_single: bool,
) -> Result<Vec<SprintPreview>> {
    let today = day_at(Timestamp::now())?;
    preview(
        &*state.db()?,
        &ticket_ids,
        sprint_id.as_deref(),
        is_single,
        &today,
    )
}

async fn sprint_column(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
) -> Result<Option<SprintColumn>> {
    let Some((workspace_id, _)) = connection(state)? else {
        return Ok(None);
    };
    let (tickets, sprints) = {
        let db = state.db()?;
        (setup::load_tickets(&db)?, setup::load_sprints(&db)?)
    };
    let (Some(tickets), Some(sprints)) = (tickets, sprints) else {
        return Ok(None);
    };
    let column = notion
        .sprint_column(secrets, &workspace_id, &tickets, &sprints.data_source_id)
        .await;
    let column = answered(state, &workspace_id, column)?;
    Ok(column.map(|is_single| SprintColumn { is_single }))
}

/// A sprint that comes from Notion.
struct KnownSprint {
    id: String,
    name: String,
    page_id: PageId,
    is_ended: bool,
    /// Whether Notion doesn't have it anymore.
    is_gone: bool,
    /// Whether its tickets are synced.
    is_synced: bool,
    teams: Option<TeamChoice>,
}

/// The soonest first.
fn known_sprints(db: &Connection, today: &Day) -> Result<Vec<KnownSprint>> {
    let mut statement = db.prepare_cached(
        "SELECT id, name, notion_page_id, end_day, sync_tickets, teams, team_people,
             notion_page_id IN (SELECT page_id FROM gone_sprint_pages) AS is_gone
         FROM sprints
         WHERE notion_page_id IS NOT NULL AND deleted_at IS NULL
         ORDER BY start_day, end_day, id",
    )?;
    let rows = statement.query_and_then([], |row| {
        Ok(KnownSprint {
            id: row.get("id")?,
            name: row.get("name")?,
            page_id: row.get::<_, String>("notion_page_id")?.try_into()?,
            is_ended: row.get::<_, String>("end_day")? < today.raw,
            is_gone: row.get("is_gone")?,
            is_synced: row.get("sync_tickets")?,
            teams: TeamChoice::read(row)?,
        })
    })?;
    rows.collect()
}

/// The names of the sprints of the pages `page_ids`.
pub(super) fn names(db: &Connection, page_ids: &[PageId]) -> Result<Vec<String>> {
    let sprints = known_sprints(db, &day_at(Timestamp::now())?)?;
    let sprints = sprints.into_iter();
    Ok(sprints
        .filter(|sprint| page_ids.contains(&sprint.page_id))
        .map(|sprint| sprint.name)
        .collect())
}

/// The sprint `id` of `sprints`, if tickets can be put in it: one that didn't end, or the last that did.
fn target<'a>(sprints: &'a [KnownSprint], id: &str) -> Result<&'a KnownSprint> {
    let sprint = sprints.iter().find(|sprint| sprint.id == id);
    let sprint = sprint.ok_or_else(|| refused("This sprint doesn't come from Notion"))?;
    if sprint.is_gone {
        return Err(refused("Notion doesn't have this sprint anymore"));
    }
    let previous = sprints.iter().rfind(|it| it.is_ended && !it.is_gone);
    if sprint.is_ended && previous.is_some_and(|it| it.id != sprint.id) {
        return Err(refused("This sprint ended, and another one did since"));
    }
    Ok(sprint)
}

/// Whether a ticket in `sprint` leaves it for the sprint `to`, instead of staying in it as in those that ended. `to` itself
/// is one of them even if it ended: the ticket is then where it was asked if it's in this one only.
fn is_replaced(sprint: &KnownSprint, to: Option<&KnownSprint>) -> bool {
    !sprint.is_ended || to.is_some_and(|to| to.id == sprint.id)
}

impl SprintEdit {
    /// With the pages of its sprints. Fails if tickets can't be put in it.
    pub(super) fn resolve(&self, db: &Connection, today: &Day) -> Result<ResolvedSprint> {
        let database = setup::load_sprints(db)?;
        let database = database.ok_or_else(|| refused("The sprints don't come from Notion"))?;
        let sprints = known_sprints(db, today)?;
        let to = self.sprint_id.as_deref();
        let to = to.map(|id| target(&sprints, id)).transpose()?;
        let open = || sprints.iter().filter(|sprint| is_replaced(sprint, to));
        Ok(ResolvedSprint {
            source: database.data_source_id,
            open: open().map(|sprint| sprint.page_id.clone()).collect(),
            expected: open()
                .filter(|sprint| self.expected.contains(&sprint.id))
                .map(|sprint| sprint.page_id.clone())
                .collect(),
            to: to.map(|sprint| sprint.page_id.clone()),
            is_single: self.is_single,
        })
    }

    /// Puts the ticket `ticket_id` in its sprint, once it's there in Notion: what the refreshes would do can be another one,
    /// e.g. an ended one if the tickets of this one aren't synced. They then keep it there.
    pub(super) fn put(&self, db: &Connection, ticket_id: &str, now: Timestamp) -> Result<()> {
        db.prepare_cached(
            "UPDATE tickets SET sprint_id = :sprint_id, updated_at = :now, updated_by = NULL
             WHERE id = :id AND deleted_at IS NULL AND sprint_id IS NOT :sprint_id",
        )?
        .execute(named_params! {
            ":id": ticket_id,
            ":sprint_id": self.sprint_id,
            ":now": now.as_second(),
        })?;
        Ok(())
    }
}

impl ResolvedSprint {
    pub(super) fn change(&self) -> SprintChange<'_> {
        SprintChange {
            source: &self.source,
            open: &self.open,
            expected: &self.expected,
            to: self.to.as_ref(),
            is_single: self.is_single,
        }
    }
}

/// What a ticket's last refresh told.
struct KnownTicket {
    /// Whether the tickets of its chantier are synced.
    is_in_synced_chantier: bool,
    /// The pages that all its columns relate it to.
    related: Vec<String>,
    /// Notion's IDs of its people.
    people: Vec<String>,
    /// The pages of the sprints that leave it out, because of its teams.
    left_out: HashSet<String>,
}

fn known_ticket(db: &Connection, id: &str) -> Result<Option<KnownTicket>> {
    let found: Option<(String, bool, String, Option<String>)> = db
        .prepare_cached(
            "SELECT tickets.notion_page_id,
                 EXISTS (
                     SELECT 1 FROM chantiers
                     WHERE chantiers.id = tickets.chantier_id AND sync_tickets AND chantiers.deleted_at IS NULL
                 ),
                 json_extract(snapshot, '$.data.relatedPageIds'),
                 json_extract(snapshot, '$.data.synced.personIds')
             FROM tickets
             JOIN ticket_links ON ticket_id = tickets.id AND notion_id = tickets.notion_page_id
             WHERE tickets.id = ?1 AND tickets.deleted_at IS NULL
                 AND json_extract(snapshot, '$.data.relatedPageIds') IS NOT NULL",
        )?
        .query_row([id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .optional()?;
    let Some((page_id, is_in_synced_chantier, related, people)) = found else {
        return Ok(None);
    };
    let left_out = db
        .prepare_cached("SELECT sprint_page_id FROM sprint_outsiders WHERE page_id = ?1")?
        .query_map([&page_id], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Some(KnownTicket {
        is_in_synced_chantier,
        related: serde_json::from_str(&related)?,
        people: people.map_or(Ok(Vec::new()), |people| serde_json::from_str(&people))?,
        left_out,
    }))
}

impl KnownTicket {
    fn is_in(&self, sprint: &KnownSprint) -> bool {
        self.related.iter().any(|id| id == sprint.page_id.as_str())
    }

    /// Whether `sprint` keeps it in todai: it's in it, and its tickets are synced with those of its teams.
    fn is_kept_by(&self, sprint: &KnownSprint) -> bool {
        sprint.is_synced && self.is_in(sprint) && !self.left_out.contains(sprint.page_id.as_str())
    }

    /// Whether `sprint` would keep it in todai for sure. `sprints` are all of them.
    fn would_be_kept_by(&self, sprint: &KnownSprint, sprints: &[KnownSprint]) -> bool {
        if !sprint.is_synced {
            return false;
        }
        if self.is_in(sprint) {
            return self.is_kept_by(sprint);
        }
        let Some(choice) = &sprint.teams else {
            return true;
        };
        let has_person = |id: &String| choice.people.iter().any(|person| person.as_str() == id);
        let is_related = |id: &PageId| self.related.iter().any(|it| it == id.as_str());
        let mut picked = choice.teams.picked.iter().flatten();
        // Its teams aren't all known here, but they're the same for a sprint with the same choice
        let mut alike = sprints.iter().filter(|it| it.teams == sprint.teams);
        choice.teams.are_all()
            || self.people.iter().any(has_person)
            || picked.any(|team| is_related(&team.id))
            || alike.any(|sprint| self.is_kept_by(sprint))
    }
}

fn preview(
    db: &Connection,
    ticket_ids: &[String],
    sprint_id: Option<&str>,
    is_single: bool,
    today: &Day,
) -> Result<Vec<SprintPreview>> {
    let sprints = known_sprints(db, today)?;
    let to = sprint_id.map(|id| target(&sprints, id)).transpose()?;
    let mut previews = Vec::with_capacity(ticket_ids.len());
    for id in ticket_ids {
        let Some(ticket) = known_ticket(db, id)? else {
            continue;
        };
        let (open, ended): (Vec<_>, Vec<_>) = sprints
            .iter()
            .filter(|sprint| ticket.is_in(sprint))
            .partition(|sprint| is_replaced(sprint, to));
        let stays_in_ended = !(is_single && to.is_some());
        let is_kept = ticket.is_in_synced_chantier
            || (stays_in_ended && ended.iter().any(|sprint| ticket.is_kept_by(sprint)))
            || to.is_some_and(|sprint| ticket.would_be_kept_by(sprint, &sprints));
        let ids = |sprints: Vec<&KnownSprint>| sprints.iter().map(|it| it.id.clone()).collect();
        previews.push(SprintPreview {
            ticket_id: id.clone(),
            ended: ids(ended),
            open: ids(open),
            can_leave: !is_kept,
        });
    }
    Ok(previews)
}

#[cfg(test)]
#[path = "sprint_change_tests.rs"]
pub(super) mod tests;
