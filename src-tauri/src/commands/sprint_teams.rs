//! The teams whose tickets a synced sprint has: the others stay in Notion. No network.

use rusqlite::{Connection, OptionalExtension, Row};
use serde::Serialize;

use crate::{
    commands::synced_tickets::is_live,
    database::models::DbTimestamp,
    errors::Result,
    notion::tickets::{FetchedTicket, TicketPage},
    team::files::{NotionName, PageId, PersonId, SprintTeams},
};

/// Which of the tickets that Notion has in a sprint are kept in it.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub(super) struct TeamChoice {
    pub teams: SprintTeams,
    /// The people whose tickets are, whatever their teams.
    pub people: Vec<PersonId>,
}

impl TeamChoice {
    /// The one of a row of `sprints`: `None` if it has all its tickets.
    pub fn read(row: &Row) -> Result<Option<Self>> {
        let teams: Option<String> = row.get("teams")?;
        let people: Option<String> = row.get("team_people")?;
        let Some(teams) = teams else {
            return Ok(None);
        };
        Ok(Some(Self {
            teams: serde_json::from_str(&teams)?,
            people: people.map_or(Ok(Vec::new()), |people| serde_json::from_str(&people))?,
        }))
    }

    /// Whether it takes the ticket of `page`. `None` if this page doesn't tell enough.
    pub fn takes(&self, page: &TicketPage) -> Option<bool> {
        let teams = &self.teams;
        let is_of = |id: &str| self.people.iter().any(|person| person.as_str() == id);
        if teams.are_all() || page.people.iter().any(|person| is_of(&person.id)) {
            return Some(true);
        }
        let of_page = page.related_by(&teams.column.id)?;
        let is_taken = match &teams.picked {
            Some(picked) => picked.iter().any(|team| of_page.ids.contains(&team.id)),
            None => !of_page.ids.is_empty(),
        };
        if is_taken {
            return Some(true);
        }
        if !of_page.is_complete {
            return None;
        }
        Some(of_page.ids.is_empty() && teams.without_team)
    }

    /// The column that it can't do without.
    pub fn needed_column(&self) -> Option<&NotionName> {
        (!self.teams.are_all()).then_some(&self.teams.column)
    }

    /// Adds the person `user_id`, unless they're already there.
    pub fn with_person(mut self, user_id: &str) -> Self {
        // Not in a team file otherwise
        if let Ok(person) = PersonId::try_from(user_id) {
            if !self.people.contains(&person) {
                self.people.push(person);
                self.people.sort_by(|a, b| a.as_str().cmp(b.as_str()));
            }
        }
        self
    }

    /// Those of `tickets` that it takes, then those that it doesn't but which the workspace has: they may have to leave.
    pub fn split(
        &self,
        db: &Connection,
        tickets: Vec<FetchedTicket>,
    ) -> Result<(Vec<FetchedTicket>, Vec<FetchedTicket>)> {
        let (taken, others): (Vec<_>, Vec<_>) = tickets
            .into_iter()
            .partition(|ticket| self.takes(&ticket.page) == Some(true));
        let mut here = Vec::new();
        for ticket in others {
            if is_live(db, &ticket.page.page_id)? {
                here.push(ticket);
            }
        }
        Ok((taken, here))
    }
}

/// The one of the sprint `id`: `None` if it has all its tickets.
pub(super) fn load(db: &Connection, id: &str) -> Result<Option<TeamChoice>> {
    let choice = db
        .prepare_cached(
            "SELECT teams, team_people FROM sprints
             WHERE id = ?1 AND notion_page_id IS NOT NULL AND deleted_at IS NULL",
        )?
        .query_and_then([id], TeamChoice::read)?
        .next()
        .transpose()?;
    Ok(choice.flatten())
}

/// The one of the last sprint that has one, other than `id`.
pub(super) fn last(db: &Connection, id: &str) -> Result<Option<TeamChoice>> {
    let choice = db
        .prepare_cached(
            "SELECT teams, team_people FROM sprints
             WHERE id <> ?1 AND teams IS NOT NULL AND notion_page_id IS NOT NULL AND deleted_at IS NULL
             ORDER BY start_day DESC, id DESC LIMIT 1",
        )?
        .query_and_then([id], TeamChoice::read)?
        .next()
        .transpose()?;
    Ok(choice.flatten())
}

/// The columns of the tickets that the synced sprints need, to tell the teams.
pub(super) fn columns(db: &Connection) -> Result<Vec<NotionName>> {
    let mut statement = db.prepare_cached(
        "SELECT teams, team_people FROM sprints
         WHERE sync_tickets AND teams IS NOT NULL AND notion_page_id IS NOT NULL AND deleted_at IS NULL",
    )?;
    let mut columns: Vec<NotionName> = Vec::new();
    for choice in statement.query_and_then([], TeamChoice::read)? {
        let column = choice?.map(|choice| choice.teams.column);
        columns.extend(column.filter(|it| !columns.iter().any(|known| known.id == it.id)));
    }
    Ok(columns)
}

/// Changes the one of the sprint `id`, if it's another one.
pub(super) fn save(
    db: &Connection,
    id: &str,
    choice: Option<&TeamChoice>,
    now: DbTimestamp,
) -> Result<()> {
    let teams = choice.map(|choice| serde_json::to_string(&choice.teams));
    let people = choice
        .filter(|choice| !choice.people.is_empty())
        .map(|choice| serde_json::to_string(&choice.people));
    db.prepare_cached(
        "UPDATE sprints SET teams = ?2, team_people = ?3, updated_at = ?4, updated_by = NULL
         WHERE id = ?1 AND (teams IS NOT ?2 OR team_people IS NOT ?3)",
    )?
    .execute((id, teams.transpose()?, people.transpose()?, now))?;
    Ok(())
}

/// Notes which `choice` the last check of the tickets of `page_id` was made with.
pub(super) fn save_check(
    db: &Connection,
    page_id: &PageId,
    choice: Option<&TeamChoice>,
) -> Result<()> {
    let choice = choice.map(serde_json::to_string).transpose()?;
    db.prepare_cached("UPDATE sprint_ticket_checks SET teams = ?2 WHERE page_id = ?1")?
        .execute((page_id.as_str(), choice))?;
    Ok(())
}

/// Whether the last check of the tickets of `page_id` was made with `choice`.
pub(super) fn is_checked(
    db: &Connection,
    page_id: &PageId,
    choice: Option<&TeamChoice>,
) -> Result<bool> {
    let choice = choice.map(serde_json::to_string).transpose()?;
    let is_same = db
        .prepare_cached("SELECT teams IS ?2 FROM sprint_ticket_checks WHERE page_id = ?1")?
        .query_row((page_id.as_str(), choice), |row| row.get(0))
        .optional()?;
    Ok(is_same.unwrap_or_default())
}

/// Notes whether each of the `sprints`, by their page, leaves out the ticket of the page `page_id`: what is asked in SQL
/// about its sprint depends on it.
pub(super) fn save_outsider<'a>(
    db: &Connection,
    page_id: &PageId,
    sprints: impl Iterator<Item = (&'a PageId, bool)>,
) -> Result<()> {
    for (sprint, is_left_out) in sprints {
        let query = if is_left_out {
            "INSERT OR IGNORE INTO sprint_outsiders (page_id, sprint_page_id) VALUES (?1, ?2)"
        } else {
            "DELETE FROM sprint_outsiders WHERE page_id = ?1 AND sprint_page_id = ?2"
        };
        db.prepare_cached(query)?
            .execute((page_id.as_str(), sprint.as_str()))?;
    }
    Ok(())
}
