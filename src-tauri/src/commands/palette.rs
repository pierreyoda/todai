//! The search of the command palette: see `openspec/changes/command-palette/design.md`.

use std::collections::HashMap;

use rusqlite::{named_params, Connection};
use serde::Serialize;
use tauri::State;

use crate::{
    commands::{
        planning::has_status,
        search::{match_query, search_notes, NoteMatch, MATCH_END, MATCH_START},
        ticket_statuses::{self, Meaning},
        tickets::{query_tickets, TicketFilter},
    },
    errors::Result,
    models::core::Ticket,
    state::AppState,
};

/// Only the best matches are returned beyond these: the user types more words to find the others.
const MAX_TICKETS: usize = 8;
const MAX_NOTES: usize = 4;

/// The non-deleted tickets and the notes matching a search, in the order to show them.
#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct PaletteResults {
    pub tickets: Vec<FoundTicket>,
    /// Whether some tickets were left out.
    pub has_more_tickets: bool,
    pub notes: Vec<NoteMatch>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FoundTicket {
    pub ticket: Ticket,
    /// Its title, with its matched words marked (see `MATCH_START`): none if it's only found by its Notion ID.
    pub title: String,
    /// Only if its title has no matched word: the part of its description around its matched words, marked.
    pub excerpt: Option<String>,
    /// Whether what's typed is the ID of one of its pages in Notion.
    pub is_by_notion_id: bool,
    /// Whether its status in Notion is one of the cancelled ones: it can be completed too.
    pub is_cancelled: bool,
}

/// The tickets (by their title, their description or the ID of their Notion page) and the notes having every word of
/// `query`, as `search_calendar`. First the tickets with this ID, then the ones that are left to do, the best matches
/// first.
#[tauri::command]
pub async fn search_palette(state: State<'_, AppState>, query: String) -> Result<PaletteResults> {
    let db = state.db()?;
    search(&db, &query)
}

fn search(db: &Connection, text: &str) -> Result<PaletteResults> {
    let Some(query) = match_query(text) else {
        return Ok(PaletteResults::default());
    };
    let mut found = match NotionId::parse(text) {
        Some(id) => tickets_of(db, &id)?,
        None => Vec::new(),
    };
    // One more, to tell whether there are more
    let limit = MAX_TICKETS + 1;
    found.extend(tickets_having(db, &query, limit, &found)?);
    let has_more_tickets = found.len() > MAX_TICKETS;
    found.truncate(MAX_TICKETS);
    let (notes, _) = search_notes(db, &query, MAX_NOTES)?;
    Ok(PaletteResults {
        tickets: read(db, &query, &found)?,
        has_more_tickets,
        notes,
    })
}

/// What a page is found by: its unique ID in Notion, e.g. `TOD-31`, or only its number.
#[derive(Debug, PartialEq)]
struct NotionId<'a> {
    prefix: Option<&'a str>,
    number: i64,
}

impl<'a> NotionId<'a> {
    fn parse(text: &'a str) -> Option<Self> {
        let text = text.trim();
        let (prefix, number) = match text.rsplit_once('-') {
            Some((prefix, number)) => (Some(prefix), number),
            None => (None, text),
        };
        let is_prefix = |it: &str| !it.is_empty() && it.chars().all(char::is_alphanumeric);
        let is_id =
            prefix.is_none_or(is_prefix) && number.bytes().all(|byte| byte.is_ascii_digit());
        // Neither an empty number nor one that's too large
        let number = number.parse().ok().filter(|_| is_id)?;
        Some(Self { prefix, number })
    }
}

/// A ticket to return.
struct Found {
    id: String,
    is_by_notion_id: bool,
    is_cancelled: bool,
}

/// Whether the ticket is cancelled, then whether it's left to do, as SQL: `:told_apart` tells the statuses.
fn state_columns() -> String {
    let is_cancelled = has_status(&ticket_statuses::names(":told_apart", Meaning::Cancelled));
    format!("{is_cancelled} AS is_cancelled, tickets.completed_at IS NOT NULL AS is_completed")
}

/// The tickets with a link to the page `id`, those that are left to do first.
fn tickets_of(db: &Connection, id: &NotionId) -> Result<Vec<Found>> {
    let mut statement = db.prepare_cached(&format!(
        "SELECT tickets.id, {}
         FROM tickets
         WHERE tickets.deleted_at IS NULL AND tickets.id IN (
             SELECT ticket_id FROM ticket_links
             WHERE kind = 'notion'
                 AND json_extract(snapshot, '$.data.uniqueId.number') = :number
                 AND (
                     :prefix IS NULL
                     OR json_extract(snapshot, '$.data.uniqueId.prefix') = :prefix COLLATE NOCASE
                 )
         )
         ORDER BY is_cancelled OR is_completed, tickets.position, tickets.id",
        state_columns()
    ))?;
    let found = statement.query_map(
        named_params! {
            ":told_apart": ticket_statuses::told_apart(db)?,
            ":number": id.number,
            ":prefix": id.prefix,
        },
        |row| {
            Ok(Found {
                id: row.get("id")?,
                is_by_notion_id: true,
                is_cancelled: row.get("is_cancelled")?,
            })
        },
    )?;
    Ok(found.collect::<rusqlite::Result<_>>()?)
}

/// Up to `max` tickets matching the FTS5 `query`, besides those already `found`: the ones that are left to do first,
/// then the best matches.
fn tickets_having(db: &Connection, query: &str, max: usize, found: &[Found]) -> Result<Vec<Found>> {
    let known: Vec<&str> = found.iter().map(|it| &*it.id).collect();
    let mut statement = db.prepare_cached(&format!(
        "SELECT tickets.id, {}
         FROM tickets_search
         JOIN tickets ON tickets.id = tickets_search.ticket_id
         WHERE tickets_search MATCH :query AND tickets.deleted_at IS NULL
             AND tickets.id NOT IN (SELECT value FROM json_each(:known))
         -- As the calendar's search, within each part
         ORDER BY is_cancelled OR is_completed, bm25(tickets_search, 0.0, 10.0, 1.0)
         LIMIT :limit",
        state_columns()
    ))?;
    let found = statement.query_map(
        named_params! {
            ":told_apart": ticket_statuses::told_apart(db)?,
            ":query": query,
            ":known": serde_json::json!(known).to_string(),
            ":limit": max as i64,
        },
        |row| {
            Ok(Found {
                id: row.get("id")?,
                is_by_notion_id: false,
                is_cancelled: row.get("is_cancelled")?,
            })
        },
    )?;
    Ok(found.collect::<rusqlite::Result<_>>()?)
}

/// The tickets `found`, in this order, with what the FTS5 `query` matches in them.
fn read(db: &Connection, query: &str, found: &[Found]) -> Result<Vec<FoundTicket>> {
    let ids: Vec<String> = found.iter().map(|it| it.id.clone()).collect();
    // Only of these: marking the words of every ticket that matches takes much longer
    let mut marked: HashMap<String, (String, String)> = db
        .prepare_cached(
            "SELECT ticket_id,
                    highlight(tickets_search, 1, :start, :end),
                    snippet(tickets_search, 2, :start, :end, '…', 12)
             FROM tickets_search
             WHERE tickets_search MATCH :query
                 AND ticket_id IN (SELECT value FROM json_each(:ids))",
        )?
        .query_map(
            named_params! {
                ":start": MATCH_START,
                ":end": MATCH_END,
                ":query": query,
                ":ids": serde_json::json!(ids).to_string(),
            },
            |row| Ok((row.get(0)?, (row.get(1)?, row.get(2)?))),
        )?
        .collect::<rusqlite::Result<_>>()?;
    let mut tickets: HashMap<String, Ticket> = query_tickets(db, &TicketFilter::ids(&ids))?
        .into_iter()
        .map(|ticket| (ticket.id.clone(), ticket))
        .collect();
    let found = found.iter().filter_map(|it| {
        let ticket = tickets.remove(&it.id)?;
        let (title, excerpt) = marked
            .remove(&it.id)
            .unwrap_or_else(|| (ticket.title.clone(), String::new()));
        let title_matches = title.contains(MATCH_START);
        Some(FoundTicket {
            excerpt: (!title_matches && excerpt.contains(MATCH_START)).then_some(excerpt),
            title,
            ticket,
            is_by_notion_id: it.is_by_notion_id,
            is_cancelled: it.is_cancelled,
        })
    });
    Ok(found.collect())
}

#[cfg(test)]
#[path = "palette_tests.rs"]
mod tests;
