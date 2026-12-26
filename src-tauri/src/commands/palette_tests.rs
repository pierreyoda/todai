use std::time::{Duration, Instant};

use super::*;
use crate::{
    commands::ticket_statuses::tests::{cancel, with_release},
    database::{open_test_database, WORKSPACE},
};

/// A ticket with this title, whose ID is `id`.
fn insert(db: &Connection, id: &str, title: &str) {
    db.execute(
        "INSERT INTO tickets (id, title, position, created_at, updated_at) VALUES (?1, ?2, '80', 0, 0)",
        [id, title],
    )
    .unwrap();
}

/// Links the ticket `id` to its page in Notion, which has this unique ID and this status.
fn link(db: &Connection, id: &str, prefix: Option<&str>, number: u64, status: &str) {
    let snapshot = serde_json::json!({
        "v": 1,
        "data": {
            "title": "",
            "uniqueId": { "prefix": prefix, "number": number },
            "status": { "name": status },
        },
    });
    db.execute(
        "INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, snapshot, created_at)
         VALUES (?1 || ?2, ?1, 'https://www.notion.so/x', 'notion', printf('%032s', ?1), ?3, 0)",
        (id, number as i64, snapshot.to_string()),
    )
    .unwrap();
    db.execute(
        "UPDATE tickets SET notion_page_id = printf('%032s', ?1) WHERE id = ?1",
        [id],
    )
    .unwrap();
}

fn complete(db: &Connection, id: &str) {
    db.execute("UPDATE tickets SET completed_at = 1 WHERE id = ?1", [id])
        .unwrap();
}

/// The IDs of the tickets found, in order.
fn found(db: &Connection, query: &str) -> Vec<String> {
    let tickets = search(db, query).unwrap().tickets;
    tickets.into_iter().map(|it| it.ticket.id).collect()
}

#[test]
fn reads_the_notion_id_that_is_typed() {
    let id = |prefix, number| Some(NotionId { prefix, number });
    assert_eq!(NotionId::parse(" TOD-31 "), id(Some("TOD"), 31));
    assert_eq!(NotionId::parse("31"), id(None, 31));
    for text in [
        "",
        "-",
        "-31",
        "TOD-",
        "TOD",
        "TOD 31",
        "a b-31",
        "31.5",
        "+31",
        "TOD-+3",
        "a-b-31",
        "99999999999999999999",
    ] {
        assert_eq!(NotionId::parse(text), None, "{text}");
    }
}

#[test]
fn finds_tickets_and_notes_with_their_matched_words() {
    let db = open_test_database(&WORKSPACE);
    insert(&db, "title", "Prepare the Événement");
    insert(&db, "description", "Call the bank");
    db.execute_batch(
        "UPDATE tickets SET description = 'After the événement' WHERE id = 'description';
         INSERT INTO notes (day, content, created_at, updated_at)
         VALUES ('2026-12-21', 'The evenement went well', 0, 0);",
    )
    .unwrap();

    let results = search(&db, "evenem").unwrap();
    assert!(!results.has_more_tickets);
    let [title, description] = &results.tickets[..] else {
        panic!("{:?}", results.tickets);
    };
    assert_eq!(title.title, "Prepare the \u{2}Événement\u{3}");
    assert_eq!(title.excerpt, None);
    assert_eq!(description.ticket.id, "description");
    assert_eq!(description.title, "Call the bank");
    assert_eq!(
        description.excerpt.as_deref(),
        Some("After the \u{2}événement\u{3}")
    );
    assert_eq!(results.notes.len(), 1);
    assert_eq!(results.notes[0].day.raw, "2026-12-21");
}

#[test]
fn nothing_is_found_without_words_nor_among_the_deleted_tickets() {
    let db = open_test_database(&WORKSPACE);
    insert(&db, "a", "Report");
    link(&db, "a", Some("TOD"), 31, "Doing");
    db.execute("UPDATE tickets SET deleted_at = 1", []).unwrap();
    for query in ["", "  ", "-", "report", "TOD-31", "31"] {
        assert_eq!(found(&db, query), [""; 0], "{query}");
    }
}

#[test]
fn the_tickets_left_to_do_come_first_and_keep_their_place_in_the_limit() {
    let (db, _) = with_release();
    cancel(&db, &["ko"]);
    for index in 0..MAX_TICKETS {
        let id = format!("dropped-{index}");
        insert(&db, &id, "Report");
        link(&db, &id, None, 100 + index as u64, "PREPROD KO");
    }
    insert(&db, "done", "Report");
    complete(&db, "done");
    // A worse match
    insert(
        &db,
        "left",
        "A much longer title for the report of the year",
    );

    let results = search(&db, "report").unwrap();
    assert_eq!(results.tickets.len(), MAX_TICKETS);
    assert!(results.has_more_tickets);
    assert_eq!(results.tickets[0].ticket.id, "left");
    assert!(!results.tickets[0].is_cancelled);
    assert!(results.tickets.iter().any(|it| it.is_cancelled));
}

#[test]
fn finds_a_ticket_by_the_id_of_its_page_before_the_others() {
    let db = open_test_database(&WORKSPACE);
    insert(&db, "page", "Export the invoices");
    link(&db, "page", Some("TOD"), 31, "Doing");
    insert(&db, "longer", "Something else");
    link(&db, "longer", Some("TOD"), 310, "Doing");
    insert(&db, "words", "Update 31 accounts");

    for query in ["TOD-31", "tod-31", " Tod-31 "] {
        let tickets = search(&db, query).unwrap().tickets;
        assert_eq!(tickets.len(), 1, "{query}");
        assert!(tickets[0].is_by_notion_id);
        assert_eq!(tickets[0].title, "Export the invoices");
        assert_eq!(tickets[0].excerpt, None);
    }
    assert_eq!(found(&db, "31"), ["page", "words"]);
    assert_eq!(found(&db, "OTHER-31"), [""; 0]);
    assert_eq!(found(&db, "3"), ["words"]);
}

#[test]
fn a_ticket_found_twice_is_returned_once() {
    let db = open_test_database(&WORKSPACE);
    insert(&db, "a", "Follow-up of TOD-31");
    link(&db, "a", Some("TOD"), 31, "Doing");
    let tickets = search(&db, "tod-31").unwrap().tickets;
    assert_eq!(tickets.len(), 1);
    assert!(tickets[0].is_by_notion_id);
    assert_eq!(tickets[0].title, "Follow-up of \u{2}TOD-31\u{3}");
}

#[test]
fn any_linked_page_finds_its_ticket_once_it_was_read() {
    let db = open_test_database(&WORKSPACE);
    insert(&db, "a", "Export");
    link(&db, "a", Some("TOD"), 31, "Doing");
    link(&db, "a", Some("BUG"), 7, "Doing");
    insert(&db, "unread", "Import");
    db.execute(
        "INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, created_at)
         VALUES ('l', 'unread', 'https://www.notion.so/x', 'notion', printf('%032s', 'x'), 0)",
        [],
    )
    .unwrap();
    assert_eq!(found(&db, "bug-7"), ["a"]);
    assert_eq!(found(&db, "31"), ["a"]);
}

/// To run alone: `cargo test palette -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement"]
fn a_large_workspace_is_searched_in_time() {
    let (db, _) = with_release();
    cancel(&db, &["ko"]);
    db.execute_batch("BEGIN").unwrap();
    for index in 0..5_000_u64 {
        let id = format!("ticket-{index}");
        insert(&db, &id, &format!("Report {index} of the export"));
        let status = if index % 9 == 0 {
            "PREPROD KO"
        } else {
            "Doing"
        };
        link(&db, &id, Some("TOD"), index, status);
        if index % 3 == 0 {
            complete(&db, &id);
        }
    }
    // As large as those of real pages
    let related = vec!["0b7c1f7a2f0e4a579d6c3f1f0c5a9e33"; 6];
    db.execute(
        "UPDATE ticket_links SET snapshot = json_set(
             snapshot, '$.data.relatedPageIds', json(?1), '$.data.title', hex(zeroblob(60)))",
        [serde_json::json!(related).to_string()],
    )
    .unwrap();
    db.execute(
        "UPDATE tickets SET description = printf('%s %s', title, hex(zeroblob(400)))",
        [],
    )
    .unwrap();
    for index in 0..1_000 {
        db.execute(
            "INSERT INTO notes (day, content, created_at, updated_at)
             VALUES (date('2020-01-01', ?1 || ' days'), ?2, 0, 0)",
            (index, "The report went well. ".repeat(40)),
        )
        .unwrap();
    }
    db.execute_batch("COMMIT").unwrap();

    for query in ["r", "report", "31", "TOD-31", "nothing", "the exp"] {
        search(&db, query).unwrap();
        let timer = Instant::now();
        search(&db, query).unwrap();
        let elapsed = timer.elapsed();
        println!("{query}: {elapsed:?}");
        assert!(elapsed < Duration::from_millis(50), "{query}: {elapsed:?}");
    }
}
