use rusqlite::{named_params, Connection};
use serde::Serialize;
use tauri::State;

use crate::{errors::Result, models::core::Day, state::AppState};

/// Put before and after each matched word of the texts returned, e.g. "Send the \u{2}report\u{3}": control characters,
/// which no one types, and the frontend splits on.
pub(super) const MATCH_START: &str = "\u{2}";
pub(super) const MATCH_END: &str = "\u{3}";

/// Only the best matches are returned beyond these, as the calendar shows all of them.
const MAX_TICKETS: usize = 500;
const MAX_NOTES: usize = 200;

/// The non-deleted tickets and the notes matching a search, the best matches first.
#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct CalendarSearchResults {
    pub tickets: Vec<TicketMatch>,
    pub notes: Vec<NoteMatch>,
    /// Whether some matches were left out: only the best ones are returned.
    pub truncated: bool,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TicketMatch {
    pub id: String,
    /// `None` while it's not planned on a day.
    pub day: Option<Day>,
    /// Its title, with its matched words marked (see `MATCH_START`).
    pub title: String,
    /// Only if its title has no matched word: the part of its description around its matched words, marked the same
    /// way, starting and/or ending with "…" when cut.
    pub excerpt: Option<String>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NoteMatch {
    pub day: Day,
    /// The part of its content around its matched words, marked as the tickets' (see `TicketMatch::excerpt`).
    pub excerpt: String,
}

/// The non-deleted tickets (by their title or description) and the notes having every word of `query`, case and accents
/// ignored, the last ones of the texts as the start of a word, so that searching finds results while typing: "rep"
/// finds "Report". Nothing for a query without words.
///
/// Up to 500 tickets and 200 notes, the best matches first (tickets matching by their title, then by their
/// description).
#[tauri::command]
pub async fn search_calendar(
    state: State<'_, AppState>,
    query: String,
) -> Result<CalendarSearchResults> {
    let db = state.db()?;
    search(&db, &query, MAX_TICKETS, MAX_NOTES)
}

fn search(
    db: &Connection,
    query: &str,
    max_tickets: usize,
    max_notes: usize,
) -> Result<CalendarSearchResults> {
    let Some(query) = match_query(query) else {
        return Ok(CalendarSearchResults::default());
    };
    let (tickets, more_tickets) = search_tickets(db, &query, max_tickets)?;
    let (notes, more_notes) = search_notes(db, &query, max_notes)?;
    Ok(CalendarSearchResults {
        tickets,
        notes,
        truncated: more_tickets || more_notes,
    })
}

/// The FTS5 query matching the texts having every word of `text`, each as a word or the start of one. Each word is
/// quoted, so that whatever is typed is searched as is, never read as FTS5's syntax (e.g. `OR`, `-`, `*`, `title:`).
/// `None` if `text` has no word (letters or digits) to search.
pub(super) fn match_query(text: &str) -> Option<String> {
    let terms: Vec<String> = text
        .split_whitespace()
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .map(|word| format!("\"{}\"*", word.replace('"', "\"\"")))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

/// Up to `max` tickets matching the FTS5 `query`, and whether there are more.
fn search_tickets(db: &Connection, query: &str, max: usize) -> Result<(Vec<TicketMatch>, bool)> {
    let mut tickets = db
        .prepare_cached(
            "SELECT tickets.id,
                    tickets.day,
                    highlight(tickets_search, 1, :start, :end),
                    snippet(tickets_search, 2, :start, :end, '…', 12)
             FROM tickets_search
             JOIN tickets ON tickets.id = tickets_search.ticket_id
             WHERE tickets_search MATCH :query AND tickets.deleted_at IS NULL
             -- Columns: ticket_id, title, description. A match in the title counts much more.
             ORDER BY bm25(tickets_search, 0.0, 10.0, 1.0)
             LIMIT :limit",
        )?
        .query_map(
            named_params! {
                ":start": MATCH_START,
                ":end": MATCH_END,
                ":query": query,
                // One more, to tell whether there are more
                ":limit": max as i64 + 1,
            },
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            },
        )?
        .map(|row| {
            let (id, day, title, excerpt) = row?;
            let title_matches = title.contains(MATCH_START);
            Ok(TicketMatch {
                id,
                day: day.map(Day::try_from).transpose()?,
                title,
                excerpt: (!title_matches && excerpt.contains(MATCH_START)).then_some(excerpt),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let more = tickets.len() > max;
    tickets.truncate(max);
    Ok((tickets, more))
}

/// Up to `max` notes matching the FTS5 `query`, and whether there are more.
pub(super) fn search_notes(
    db: &Connection,
    query: &str,
    max: usize,
) -> Result<(Vec<NoteMatch>, bool)> {
    let mut notes = db
        .prepare_cached(
            "SELECT day, snippet(notes_search, 1, :start, :end, '…', 16)
             FROM notes_search
             WHERE notes_search MATCH :query
             ORDER BY rank
             LIMIT :limit",
        )?
        .query_map(
            named_params! {
                ":start": MATCH_START,
                ":end": MATCH_END,
                ":query": query,
                ":limit": max as i64 + 1,
            },
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )?
        .map(|row| {
            let (day, excerpt) = row?;
            Ok(NoteMatch {
                day: day.try_into()?,
                excerpt,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let more = notes.len() > max;
    notes.truncate(max);
    Ok((notes, more))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::{open_test_database, WORKSPACE};

    /// Inserts a ticket of `day`, returning its ID.
    fn insert_ticket(db: &Connection, day: &str, title: &str, description: Option<&str>) -> String {
        let id = uuid::Uuid::now_v7().to_string();
        db.execute(
            "INSERT INTO tickets (id, day, title, description, position, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 'a', 0, 0)",
            (&id, day, title, description),
        )
        .unwrap();
        id
    }

    fn save_note(db: &Connection, day: &str, content: &str) {
        db.execute(
            "INSERT INTO notes (day, content, created_at, updated_at) VALUES (?1, ?2, 0, 0)
             ON CONFLICT (day) DO UPDATE SET content = excluded.content",
            (day, content),
        )
        .unwrap();
    }

    fn results(db: &Connection, query: &str) -> CalendarSearchResults {
        search(db, query, MAX_TICKETS, MAX_NOTES).unwrap()
    }

    /// The titles of the tickets found, as returned (marked).
    fn titles(db: &Connection, query: &str) -> Vec<String> {
        results(db, query)
            .tickets
            .into_iter()
            .map(|ticket| ticket.title)
            .collect()
    }

    fn note_days(db: &Connection, query: &str) -> Vec<String> {
        results(db, query)
            .notes
            .into_iter()
            .map(|note| note.day.raw)
            .collect()
    }

    #[test]
    fn finds_tickets_by_words_ignoring_case_and_accents() {
        let db = open_test_database(&WORKSPACE);
        insert_ticket(&db, "2026-10-10", "Prepare the Événement", None);
        insert_ticket(&db, "2026-10-11", "Something else", None);

        for query in ["evenement", "ÉVÉNEMENT", "  événement  "] {
            assert_eq!(
                titles(&db, query),
                ["Prepare the \u{2}Événement\u{3}"],
                "{query}"
            );
        }
        assert_eq!(
            titles(&db, "PRÉPARE evenement"),
            ["\u{2}Prepare\u{3} the \u{2}Événement\u{3}"]
        );
    }

    #[test]
    fn words_are_also_found_by_their_start() {
        let db = open_test_database(&WORKSPACE);
        insert_ticket(&db, "2026-10-10", "Send the report", None);

        assert_eq!(titles(&db, "rep"), ["Send the \u{2}report\u{3}"]);
        assert_eq!(
            titles(&db, "se rep"),
            ["\u{2}Send\u{3} the \u{2}report\u{3}"]
        );
        // Not within a word
        assert!(titles(&db, "port").is_empty());
    }

    #[test]
    fn tickets_need_every_word_in_their_title_or_description() {
        let db = open_test_database(&WORKSPACE);
        let both = insert_ticket(&db, "2026-10-10", "Report", Some("Due on Friday"));
        insert_ticket(&db, "2026-10-11", "Report", None);
        insert_ticket(&db, "2026-10-12", "Friday drinks", None);

        let found: Vec<String> = results(&db, "report friday")
            .tickets
            .into_iter()
            .map(|ticket| ticket.id)
            .collect();
        assert_eq!(found, [both]);
    }

    #[test]
    fn tickets_matching_by_their_description_come_with_an_excerpt_of_it() {
        let db = open_test_database(&WORKSPACE);
        insert_ticket(
            &db,
            "2026-10-10",
            "Call the bank",
            Some("Ask about the **mortgage** rate"),
        );
        insert_ticket(
            &db,
            "2026-10-11",
            "Mortgage paperwork",
            Some("Mortgage forms"),
        );

        let tickets = results(&db, "mortgage").tickets;
        // The title match first, without an excerpt: its title shows why it matches
        assert_eq!(tickets[0].title, "\u{2}Mortgage\u{3} paperwork");
        assert_eq!(tickets[0].excerpt, None);
        assert_eq!(tickets[1].title, "Call the bank");
        assert_eq!(
            tickets[1].excerpt.as_deref(),
            Some("Ask about the **\u{2}mortgage\u{3}** rate")
        );
        assert_eq!(tickets[1].day.as_ref().unwrap().raw, "2026-10-10");
    }

    #[test]
    fn long_descriptions_are_cut_around_their_matches() {
        let db = open_test_database(&WORKSPACE);
        let filler = "word ".repeat(40);
        insert_ticket(
            &db,
            "2026-10-10",
            "Title",
            Some(&format!("{filler}needle {filler}")),
        );

        let excerpt = results(&db, "needle").tickets[0].excerpt.clone().unwrap();
        assert!(
            excerpt.starts_with('…') && excerpt.ends_with('…'),
            "{excerpt}"
        );
        assert!(excerpt.contains("\u{2}needle\u{3}"), "{excerpt}");
        assert!(excerpt.len() < 100, "{excerpt}");
    }

    #[test]
    fn follows_the_tickets_changes() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-10", "Draft", None);

        db.execute(
            "UPDATE tickets SET title = 'Final version' WHERE id = ?1",
            [&id],
        )
        .unwrap();
        assert!(titles(&db, "draft").is_empty());
        assert_eq!(titles(&db, "final"), ["\u{2}Final\u{3} version"]);

        db.execute(
            "UPDATE tickets SET description = 'Proofread' WHERE id = ?1",
            [&id],
        )
        .unwrap();
        assert_eq!(results(&db, "proofread").tickets.len(), 1);

        // Unchanged by what's not indexed
        db.execute(
            "UPDATE tickets SET completed_at = 1, day = '2026-10-12' WHERE id = ?1",
            [&id],
        )
        .unwrap();
        assert_eq!(
            results(&db, "final").tickets[0].day.as_ref().unwrap().raw,
            "2026-10-12"
        );

        db.execute("DELETE FROM tickets WHERE id = ?1", [&id])
            .unwrap();
        assert!(titles(&db, "final").is_empty());
        let indexed: i64 = db
            .query_row("SELECT COUNT(*) FROM tickets_search", [], |r| r.get(0))
            .unwrap();
        assert_eq!(indexed, 0);
    }

    #[test]
    fn only_indexes_a_ticket_again_once_its_text_changes() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-10", "Draft", None);
        // The rows changed by `update`, with those of the index
        let changed = |update: &str| {
            let before = db.total_changes();
            db.execute(&format!("UPDATE tickets SET {update} WHERE id = ?1"), [&id])
                .unwrap();
            db.total_changes() - before
        };

        // As `update_ticket` does, whatever it changes
        assert_eq!(changed("title = COALESCE(NULL, title), urgent = 1"), 1);
        assert_eq!(changed("title = title, description = description"), 1);

        assert!(changed("title = 'Final'") > 1);
        assert!(changed("description = 'Proofread'") > 1);
        assert_eq!(titles(&db, "proofread").len(), 1);
        assert!(changed("description = NULL") > 1);
        assert!(titles(&db, "proofread").is_empty());
        assert_eq!(titles(&db, "final").len(), 1);
    }

    #[test]
    fn deleted_tickets_are_left_out_until_restored() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-10", "Groceries", None);

        db.execute("UPDATE tickets SET deleted_at = 1 WHERE id = ?1", [&id])
            .unwrap();
        assert!(titles(&db, "groceries").is_empty());

        db.execute("UPDATE tickets SET deleted_at = NULL WHERE id = ?1", [&id])
            .unwrap();
        assert_eq!(titles(&db, "groceries").len(), 1);
    }

    #[test]
    fn finds_notes_with_an_excerpt_and_follows_their_changes() {
        let db = open_test_database(&WORKSPACE);
        save_note(&db, "2026-10-10", "# Retro\n\nThe *déploiement* went well");
        save_note(&db, "2026-10-11", "Nothing to see");

        let notes = results(&db, "deploiement").notes;
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].day.raw, "2026-10-10");
        assert_eq!(
            notes[0].excerpt,
            "# Retro\n\nThe *\u{2}déploiement\u{3}* went well"
        );

        save_note(&db, "2026-10-10", "Rewritten");
        assert!(note_days(&db, "deploiement").is_empty());
        assert_eq!(note_days(&db, "rewritten"), ["2026-10-10"]);

        db.execute("DELETE FROM notes WHERE day = '2026-10-10'", [])
            .unwrap();
        assert!(note_days(&db, "rewritten").is_empty());
    }

    #[test]
    fn searches_what_is_typed_as_is() {
        let db = open_test_database(&WORKSPACE);
        insert_ticket(&db, "2026-10-10", "Fix PR-123 (urgent) \"now\"", None);
        insert_ticket(&db, "2026-10-11", "Cats OR dogs", None);

        // FTS5's syntax, taken literally rather than failing or changing the search
        for query in [
            "\"",
            "\"now",
            "(urgent",
            "pr-123",
            "PR-",
            "title:fix",
            "*",
            "-",
            "NOT",
            "AND OR",
            "^fix",
            "fix +",
            "🙂",
        ] {
            search(&db, query, MAX_TICKETS, MAX_NOTES)
                .unwrap_or_else(|error| panic!("{query}: {error:?}"));
        }
        assert_eq!(results(&db, "pr-123").tickets.len(), 1);
        assert_eq!(results(&db, "\"now\"").tickets.len(), 1);
        assert_eq!(results(&db, "(urgent)").tickets.len(), 1);
        // "OR" is a word here, not an operator
        assert_eq!(titles(&db, "cats or"), ["\u{2}Cats\u{3} \u{2}OR\u{3} dogs"]);
        assert!(titles(&db, "title:fix").is_empty());
    }

    #[test]
    fn finds_nothing_without_words() {
        let db = open_test_database(&WORKSPACE);
        insert_ticket(&db, "2026-10-10", "Anything", None);
        save_note(&db, "2026-10-10", "Anything");

        for query in ["", "   ", "- * \"", "🙂"] {
            let found = results(&db, query);
            assert!(
                found.tickets.is_empty() && found.notes.is_empty(),
                "{query}"
            );
            assert!(!found.truncated);
        }
    }

    #[test]
    fn returns_the_best_matches_up_to_a_maximum() {
        let db = open_test_database(&WORKSPACE);
        for i in 0..3 {
            insert_ticket(&db, "2026-10-10", &format!("Other {i}"), Some("Plan"));
        }
        insert_ticket(&db, "2026-10-11", "Plan", None);
        for day in ["2026-10-10", "2026-10-11", "2026-10-12"] {
            save_note(&db, day, "Plan");
        }

        let found = search(&db, "plan", 2, 3).unwrap();
        assert_eq!(found.tickets.len(), 2);
        // Its title matching, it comes first
        assert_eq!(found.tickets[0].title, "\u{2}Plan\u{3}");
        assert_eq!(found.notes.len(), 3);
        assert!(found.truncated);

        let found = search(&db, "plan", 4, 2).unwrap();
        assert_eq!((found.tickets.len(), found.notes.len()), (4, 2));
        assert!(found.truncated);

        assert!(!search(&db, "plan", 4, 3).unwrap().truncated);
    }

    #[test]
    fn results_serialize_for_the_frontend() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-10", "Report", None);
        save_note(&db, "2026-10-11", "Report");
        assert_eq!(
            serde_json::to_value(results(&db, "report")).unwrap(),
            serde_json::json!({
                "tickets": [{ "id": id, "day": "2026-10-10", "title": "\u{2}Report\u{3}", "excerpt": null }],
                "notes": [{ "day": "2026-10-11", "excerpt": "\u{2}Report\u{3}" }],
                "truncated": false,
            })
        );
    }

    #[test]
    fn tickets_without_a_day_are_found_too() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-10", "Plan the trip", None);
        db.execute("UPDATE tickets SET day = NULL", []).unwrap();
        let found = search(&db, "trip", 10, 10).unwrap();
        assert_eq!(found.tickets.len(), 1);
        assert_eq!((&found.tickets[0].id, &found.tickets[0].day), (&id, &None));
    }
}
