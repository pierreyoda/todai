//! Each line of the tables of `openspec/changes/notion-sprint-tickets/design.md` about the sprint and the chantier.

use rusqlite::OptionalExtension;
use serde_json::json;

use super::*;
use crate::{
    commands::{
        chantiers::{
            self,
            tests::{page as chantier_page, NOW},
        },
        synced_tickets::{self, Departures, PullRequests, TicketSync},
        ticket_sync::tests::{
            apply_at, chantier as scope, in_chantiers, insert_regular, places, plan, stopped,
            two_chantiers,
        },
        tickets::{
            query_tickets,
            tests::{move_to_sprint, restore},
            TicketFilter,
        },
    },
    notion::{
        sprints::tests::{setup as sprints_setup, sprint_id},
        tickets::tests::{chantier_id, fetched, in_sprints, ticket_id, ticket_json},
    },
};

/// Around the day of the tests, 2026-12-22: 41 and 42 ended, 43 is the current one, and 44 and 45 are next.
const SPRINTS: [(u32, &str, &str); 5] = [
    (41, "2026-11-23", "2026-12-06"),
    (42, "2026-12-07", "2026-12-20"),
    (43, "2026-12-21", "2027-01-03"),
    (44, "2027-01-04", "2027-01-17"),
    (45, "2027-01-18", "2027-01-31"),
];

/// A workspace with the chantiers `c1` and `c2`, and with the sprints `s41` to `s45`: those of `synced` are synced.
pub(in crate::commands) fn workspace(synced: &[u32]) -> Connection {
    let db = two_chantiers();
    setup::save_sprints(&db, Some(&sprints_setup()), NOW).unwrap();
    for (n, start, end) in SPRINTS {
        db.execute(
            "INSERT INTO sprints (id, name, start_day, end_day, notion_page_id, sync_tickets, created_at, updated_at)
             VALUES ('s' || ?1, 'Sprint ' || ?1, ?2, ?3, ?4, ?5, 0, 0)",
            (n, start, end, sprint_id(n).as_str(), synced.contains(&n)),
        )
        .unwrap();
    }
    db
}

pub(in crate::commands) fn set_synced(db: &Connection, table: &str, id: &str, is_synced: bool) {
    let query = format!("UPDATE {table} SET sync_tickets = ?2 WHERE id = ?1");
    db.execute(&query, (id, is_synced)).unwrap();
}

/// The ticket `n`, in these sprints and in these chantiers in Notion.
pub(in crate::commands) fn ticket(n: u32, sprints: &[u32], chantiers: &[u32]) -> FetchedTicket {
    let mut page = in_sprints(ticket_json(n, &[]), sprints);
    page["properties"]["Chantiers"] = in_chantiers(chantiers);
    fetched(page)
}

pub(in crate::commands) fn finished(mut ticket: FetchedTicket) -> FetchedTicket {
    ticket.page.is_finished = true;
    ticket
}

/// With more sprints, or chantiers, than Notion gives.
fn cut(n: u32, column: &str, sprints: &[u32], chantiers: &[u32]) -> FetchedTicket {
    let mut page = in_sprints(ticket_json(n, &[]), sprints);
    page["properties"]["Chantiers"] = in_chantiers(chantiers);
    page["properties"][column]["has_more"] = json!(true);
    fetched(page)
}

/// The sprint and the chantier of the ticket of the page `n`, if it has one that isn't deleted.
pub(in crate::commands) fn place_of(
    db: &Connection,
    n: u32,
) -> Option<(Option<String>, Option<String>)> {
    db.query_row(
        "SELECT sprint_id, chantier_id FROM tickets WHERE notion_page_id = ?1 AND deleted_at IS NULL",
        [ticket_id(n).as_str()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
    .unwrap()
}

fn sprint_of(db: &Connection, n: u32) -> Option<String> {
    place_of(db, n).unwrap().0
}

fn chantier_of(db: &Connection, n: u32) -> Option<String> {
    place_of(db, n).unwrap().1
}

pub(in crate::commands) fn id_of(db: &Connection, n: u32) -> String {
    let query = "SELECT id FROM tickets WHERE notion_page_id = ?1";
    db.query_row(query, [ticket_id(n).as_str()], |row| row.get(0))
        .unwrap()
}

/// `(sprint_id, chantier_id, is synced, is deleted)`, by ID.
pub(in crate::commands) fn row(
    db: &Connection,
    id: &str,
) -> (Option<String>, Option<String>, bool, bool) {
    db.query_row(
        "SELECT sprint_id, chantier_id, notion_page_id IS NOT NULL, deleted_at IS NOT NULL FROM tickets WHERE id = ?1",
        [id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )
    .unwrap()
}

pub(in crate::commands) fn set_sprint(db: &Connection, n: u32, sprint: Option<&str>) {
    let query = "UPDATE tickets SET sprint_id = ?2 WHERE notion_page_id = ?1";
    db.execute(query, (ticket_id(n).as_str(), sprint)).unwrap();
}

pub(in crate::commands) fn some(id: &str) -> Option<String> {
    Some(id.into())
}

fn on(day: &str) -> Day {
    day.to_string().try_into().unwrap()
}

/// Applies `tickets` on another day than the one of the tests.
fn apply_on(db: &Connection, day: &str, tickets: &[FetchedTicket]) -> Departures {
    let mut sync = TicketSync {
        places: Places::load(db, on(day)).unwrap(),
        pull_requests: &PullRequests::default(),
        now: NOW,
    };
    sync.apply(db, tickets).unwrap()
}

/// The page of the chantier `n`.
pub(in crate::commands) fn chantier(n: u32, title: &str) -> ChantierPage {
    ChantierPage {
        page_id: chantier_id(n),
        ..chantier_page(n, title)
    }
}

/// Applies `tickets`, once these chantiers were read.
fn apply_with(db: &Connection, chantiers: &[(u32, Option<&str>)], tickets: &[FetchedTicket]) {
    let read = chantiers.iter().map(|(n, title)| {
        let page = title.map(|title| chantier(*n, title));
        (chantier_id(*n), page)
    });
    let mut sync = TicketSync {
        places: places(db).with_read(read.collect()),
        pull_requests: &PullRequests::default(),
        now: NOW,
    };
    sync.apply(db, tickets).unwrap();
}

/// The chantiers that aren't deleted, but `c1` and `c2`: their name, and whether a sprint added them.
pub(in crate::commands) fn others(db: &Connection) -> Vec<(String, bool)> {
    let mut statement = db
        .prepare(
            "SELECT name, from_sprint FROM chantiers WHERE deleted_at IS NULL AND id NOT IN ('c1', 'c2') ORDER BY name",
        )
        .unwrap();
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
    rows.unwrap().map(|row| row.unwrap()).collect()
}

#[test]
fn a_new_ticket_goes_to_the_current_sprint_then_to_the_first_next_one_then_to_the_last_ended_one() {
    let cases: [(&[u32], &[u32], &str); 6] = [
        // The synced sprints, those of the page, and the one that it gets
        (&[42, 43, 44], &[42, 43, 44], "s43"),
        (&[42, 44, 45], &[42, 45, 44], "s44"),
        (&[41, 42], &[41, 42], "s42"),
        (&[42], &[42, 43], "s42"),
        (&[43, 44], &[42, 44], "s44"),
        (&[41, 42, 43], &[41], "s41"),
    ];
    for (synced, of_page, expected) in cases {
        let db = workspace(synced);
        apply_at(&db, &[ticket(1, of_page, &[])], NOW);
        assert_eq!(sprint_of(&db, 1), some(expected), "{synced:?} {of_page:?}");
    }
    // In no synced sprint, nor chantier
    let db = workspace(&[43]);
    apply_at(&db, &[ticket(1, &[44], &[1])], NOW);
    assert_eq!(place_of(&db, 1), None);
}

#[test]
fn an_incomplete_ticket_follows_the_sprints_but_not_a_complete_one() {
    let db = workspace(&[42]);
    let pages = || {
        [
            ticket(1, &[42, 43], &[]),
            finished(ticket(2, &[42, 43], &[])),
        ]
    };
    apply_on(&db, "2026-12-15", &pages());
    assert_eq!(
        [1, 2].map(|n| sprint_of(&db, n)),
        [some("s42"), some("s42")]
    );
    // The user starts the next one while the first one is current
    set_synced(&db, "sprints", "s43", true);
    apply_on(&db, "2026-12-20", &pages());
    assert_eq!(
        [1, 2].map(|n| sprint_of(&db, n)),
        [some("s42"), some("s42")]
    );
    // The first one ended
    apply_on(&db, "2026-12-21", &pages());
    assert_eq!(
        [1, 2].map(|n| sprint_of(&db, n)),
        [some("s43"), some("s42")]
    );
    // A complete one that is in none of them does
    apply_on(&db, "2026-12-21", &[finished(ticket(3, &[42, 43], &[]))]);
    assert_eq!(sprint_of(&db, 3), some("s43"));
}

#[test]
fn an_ended_sprint_takes_no_ticket_from_another_sprint() {
    let db = workspace(&[42]);
    apply_at(&db, &[ticket(1, &[42], &[])], NOW);
    for moved in [Some("s44"), None] {
        // The user moves it once the sprint ended
        set_sprint(&db, 1, moved);
        apply_at(&db, &[ticket(1, &[42], &[])], NOW);
        assert_eq!(sprint_of(&db, 1).as_deref(), moved);
    }
    // But at the start, it takes those without a sprint
    let start = |db: &Connection| {
        let mut sync = TicketSync {
            places: places(db).starting(),
            pull_requests: &PullRequests::default(),
            now: NOW,
        };
        sync.apply(db, &[ticket(1, &[42], &[])]).unwrap();
    };
    start(&db);
    assert_eq!(sprint_of(&db, 1), some("s42"));
    set_sprint(&db, 1, Some("s44"));
    start(&db);
    assert_eq!(sprint_of(&db, 1), some("s44"));
    // The one where it was in Notion isn't its sprint there anymore
    let db = workspace(&[42, 43]);
    apply_at(&db, &[ticket(1, &[43], &[])], NOW);
    apply_at(&db, &[ticket(1, &[42], &[])], NOW);
    assert_eq!(sprint_of(&db, 1), some("s42"));
}

#[test]
fn a_ticket_in_no_synced_sprint_leaves_the_one_of_notion_but_not_the_one_of_the_user() {
    let db = workspace(&[43]);
    set_synced(&db, "chantiers", "c1", true);
    apply_at(&db, &[ticket(1, &[43], &[1]), ticket(2, &[], &[1])], NOW);
    assert_eq!(sprint_of(&db, 2), None);
    // Also in a synced sprint that the user picked
    for picked in ["s43", "s44"] {
        set_sprint(&db, 2, Some(picked));
        let left = apply_at(&db, &[ticket(1, &[44], &[1]), ticket(2, &[], &[1])], NOW);
        assert_eq!(left, Departures::default());
        assert_eq!(place_of(&db, 1), Some((None, some("c1"))));
        assert_eq!(sprint_of(&db, 2).as_deref(), Some(picked));
    }
}

#[test]
fn a_page_with_more_sprints_than_given_keeps_its_ticket_where_it_is() {
    let db = workspace(&[43]);
    apply_at(&db, &[ticket(1, &[43], &[])], NOW);
    let left = apply_at(&db, &[cut(1, "Sprint", &[41], &[])], NOW);
    assert_eq!(left, Departures::default());
    assert_eq!(sprint_of(&db, 1), some("s43"));
    // Nor without any column for the sprints
    let mut page = ticket_json(1, &[]);
    page["properties"]["Chantiers"] = in_chantiers(&[]);
    apply_at(&db, &[ticket(1, &[43], &[])], NOW);
    assert_eq!(apply_at(&db, &[fetched(page)], NOW), Departures::default());
    assert_eq!(sprint_of(&db, 1), some("s43"));
    // Maybe in a synced one, but it has no ticket yet
    apply_at(&db, &[cut(2, "Sprint", &[41], &[])], NOW);
    assert_eq!(place_of(&db, 2), None);
}

#[test]
fn a_page_that_leaves_the_sprints_and_the_chantiers_takes_its_ticket_out() {
    let db = workspace(&[43]);
    let all: Vec<_> = (1..=4).map(|n| ticket(n, &[43], &[2])).collect();
    apply_at(&db, &all, NOW);
    assert_eq!(place_of(&db, 1), Some((some("s43"), some("c2"))));
    let ids = [1, 2, 3, 4].map(|n| id_of(&db, n));
    plan(&db, &ids[1]);
    plan(&db, &ids[2]);
    set_sprint(&db, 3, Some("s44"));
    let mut trashed = in_sprints(ticket_json(4, &[]), &[43]);
    trashed["in_trash"] = json!(true);
    let out = |n| ticket(n, &[44], &[2]);
    let left = apply_at(&db, &[out(1), out(2), out(3), fetched(trashed)], NOW);
    let expected = Departures {
        deleted: 2,
        kept: 2,
    };
    assert_eq!(left, expected);
    assert!(row(&db, &ids[0]).3 && row(&db, &ids[3]).3);
    assert_eq!(row(&db, &ids[1]), (None, None, false, false));
    // The user picked this one
    assert_eq!(row(&db, &ids[2]), (some("s44"), None, false, false));
    // It comes back
    apply_at(&db, &all[..1], NOW);
    assert_eq!(id_of(&db, 1), ids[0]);
    assert_eq!(place_of(&db, 1), Some((some("s43"), some("c2"))));
}

#[test]
fn the_chantier_is_a_synced_one_then_one_of_the_user_then_an_added_one_then_a_new_one() {
    let db = workspace(&[43]);
    let all = |n| ticket(n, &[43], &[4, 3, 2, 1]);
    // Notion's order, among those that the workspace doesn't have
    db.execute("UPDATE chantiers SET deleted_at = 1", [])
        .unwrap();
    db.execute(
        "UPDATE chantiers SET notion_page_id = NULL, from_sprint = 1",
        [],
    )
    .unwrap();
    apply_with(&db, &[(4, Some("Four")), (3, Some("Three"))], &[all(1)]);
    let four = chantier_of(&db, 1).unwrap();
    assert_eq!(others(&db), [("Four".to_string(), true)]);
    // An added one, even if another one is before it in Notion
    apply_with(&db, &[(3, Some("Three"))], &[ticket(2, &[43], &[3, 4])]);
    assert_eq!(chantier_of(&db, 2), Some(four.clone()));
    assert_eq!(others(&db).len(), 1);
    // One of the user
    for (n, id) in [(1, "c1"), (2, "c2")] {
        db.execute(
            "UPDATE chantiers SET deleted_at = NULL, notion_page_id = ?2, from_sprint = 0 WHERE id = ?1",
            (id, chantier_id(n).as_str()),
        )
        .unwrap();
    }
    apply_at(&db, &[all(1)], NOW);
    assert_eq!(chantier_of(&db, 1), some("c2"));
    // The ticket stays where it is, when it's as good
    apply_at(&db, &[ticket(1, &[43], &[1, 2])], NOW);
    assert_eq!(chantier_of(&db, 1), some("c2"));
    // A synced one
    set_synced(&db, "chantiers", "c1", true);
    apply_at(&db, &[all(1)], NOW);
    assert_eq!(chantier_of(&db, 1), some("c1"));
}

#[test]
fn a_ticket_without_a_chantier_in_notion_has_none() {
    let db = workspace(&[43]);
    apply_at(&db, &[ticket(1, &[43], &[1])], NOW);
    apply_at(&db, &[ticket(1, &[43], &[])], NOW);
    assert_eq!(place_of(&db, 1), Some((some("s43"), None)));
    // Unless Notion gives more of them
    apply_at(&db, &[ticket(1, &[43], &[1])], NOW);
    apply_at(&db, &[cut(1, "Chantiers", &[43], &[])], NOW);
    assert_eq!(chantier_of(&db, 1), some("c1"));
}

#[test]
fn an_unknown_chantier_is_only_added_once_read() {
    let db = workspace(&[43]);
    apply_at(&db, &[ticket(1, &[43], &[1])], NOW);
    let moved = [
        ticket(1, &[43], &[8, 9]),
        ticket(2, &[43], &[9, 7]),
        ticket(3, &[43], &[1, 6]),
        ticket(4, &[44], &[5]),
    ];
    let to_read = places(&db).chantiers_to_read(moved.iter());
    assert_eq!(to_read, [8, 9, 7].map(chantier_id));
    apply_at(&db, &moved, NOW);
    assert_eq!(chantier_of(&db, 1), some("c1"));
    assert_eq!(chantier_of(&db, 2), None);
    assert!(others(&db).is_empty());
    // One that the token can't read, or that isn't a chantier, is ignored
    let read = [(8, None), (9, Some("Nine")), (7, Some("Seven"))];
    apply_with(&db, &read, &moved);
    assert_eq!(others(&db), [("Nine".to_string(), true)]);
    let nine = chantier_of(&db, 1).unwrap();
    assert_eq!(chantier_of(&db, 2), Some(nine.clone()));
    let id = ItemId::of_notion_page(&chantier_id(9), chantier(9, "").created_at).unwrap();
    assert_eq!(nine, id.as_str());
    apply_with(&db, &[(8, None)], &[ticket(1, &[43], &[8])]);
    assert_eq!(chantier_of(&db, 1), None);
}

#[test]
fn a_chantier_that_the_user_deleted_or_unlinked_is_not_added_again() {
    let removals: [&dyn Fn(&mut Connection); 3] = [
        &|db| {
            db.execute("UPDATE chantiers SET deleted_at = 1 WHERE id = 'c1'", [])
                .unwrap();
        },
        &|db| chantiers::unlink(db, "c1", NOW).unwrap(),
        // One that came from its page, then lost it, as with a teammate
        &|db| {
            let id = ItemId::of_notion_page(&chantier_id(1), chantier(1, "").created_at).unwrap();
            db.execute(
                "UPDATE chantiers SET id = ?1, notion_page_id = NULL WHERE id = 'c1'",
                [id.as_str()],
            )
            .unwrap();
        },
    ];
    for remove in removals {
        let mut db = workspace(&[43]);
        remove(&mut db);
        let read = [(1, Some("One")), (9, Some("Nine"))];
        let tickets = [ticket(1, &[43], &[1]), ticket(2, &[43], &[1, 9])];
        assert_eq!(
            places(&db).chantiers_to_read(tickets.iter()),
            [chantier_id(9)]
        );
        apply_with(&db, &read, &tickets);
        assert_eq!(chantier_of(&db, 1), None);
        assert!(chantier_of(&db, 2).is_some());
        assert!(others(&db).contains(&("Nine".to_string(), true)));
        assert!(!others(&db).contains(&("One".to_string(), true)));
    }
}

#[test]
fn a_ticket_that_is_only_in_a_synced_chantier_adds_none() {
    let db = workspace(&[43]);
    set_synced(&db, "chantiers", "c1", true);
    let tickets = [ticket(1, &[44], &[9, 2, 1])];
    assert!(places(&db).chantiers_to_read(tickets.iter()).is_empty());
    apply_with(&db, &[(9, Some("Nine"))], &tickets);
    assert_eq!(place_of(&db, 1), Some((None, some("c1"))));
    assert!(others(&db).is_empty());
    // Once out of it, a synced sprint keeps it synced, with its new chantier
    apply_at(&db, &[ticket(1, &[43], &[2])], NOW);
    assert_eq!(place_of(&db, 1), Some((some("s43"), some("c2"))));
}

#[test]
fn a_chantier_that_stops_keeps_the_tickets_of_a_synced_sprint() {
    let db = workspace(&[43]);
    set_synced(&db, "chantiers", "c1", true);
    let tickets = [
        ticket(1, &[43], &[1]),
        ticket(2, &[], &[1]),
        ticket(3, &[], &[1]),
        ticket(4, &[], &[1]),
    ];
    apply_at(&db, &tickets, NOW);
    // Picked by the user: even a synced one is a value of theirs
    set_sprint(&db, 3, Some("s43"));
    set_sprint(&db, 4, Some("s44"));
    let ids = [1, 2, 3, 4].map(|n| id_of(&db, n));
    let expected = stopped(1, 2, 1);
    let scope = scope("c1");
    for _ in 0..2 {
        assert_eq!(synced_tickets::count_stop(&db, &scope).unwrap(), expected);
    }
    assert_eq!(synced_tickets::stop(&db, &[scope], NOW).unwrap(), expected);
    assert_eq!(row(&db, &ids[0]), (some("s43"), some("c1"), true, false));
    assert!(row(&db, &ids[1]).3);
    assert_eq!(row(&db, &ids[2]), (some("s43"), some("c1"), false, false));
    assert_eq!(row(&db, &ids[3]), (some("s44"), some("c1"), false, false));
}

#[test]
fn the_sprint_of_a_placed_ticket_is_locked_until_its_end() {
    let mut db = workspace(&[42, 43]);
    insert_regular(&db, "mine", 9);
    let tickets = [ticket(1, &[43], &[]), ticket(2, &[42], &[])];
    apply_at(&db, &tickets, NOW);
    let [placed, ended] = [1, 2].map(|n| id_of(&db, n));
    let is_locked =
        |id: &str, day: &str| synced_tickets::is_sprint_locked(&db, id, &on(day)).unwrap();
    assert!(is_locked(&placed, "2026-12-22") && is_locked(&placed, "2027-01-03"));
    assert!(!is_locked(&placed, "2027-01-04") && !is_locked(&ended, "2026-12-22"));
    assert!(!is_locked("mine", "2026-12-22") && !is_locked("unknown", "2026-12-22"));
    let listed = query_tickets(
        &db,
        &TicketFilter::ids(&[placed.clone(), ended.clone(), "mine".into()]),
    )
    .unwrap();
    assert_eq!(listed.len(), 3);
    for ticket in listed {
        // The day it ends is known from the sprint
        let is_placed = ticket.notion.map(|page| page.is_placed);
        assert_eq!(is_placed, (ticket.id != "mine").then_some(true));
    }

    // As the commands tell, whatever the day of this test
    db.execute(
        "UPDATE sprints SET end_day = '9999-12-31' WHERE id = 's43'",
        [],
    )
    .unwrap();
    db.execute(
        "UPDATE sprints SET start_day = '2000-01-01', end_day = '2000-01-02' WHERE id = 's42'",
        [],
    )
    .unwrap();
    for to in [Some("s44"), None] {
        let refused = move_to_sprint(&mut db, &[&ended, &placed], to).unwrap_err();
        assert!(refused
            .to_string()
            .contains("sprint of this ticket comes from Notion"));
        assert_eq!(row(&db, &ended).0, some("s42"));
    }
    move_to_sprint(&mut db, &[&placed], Some("s43")).unwrap();
    move_to_sprint(&mut db, &[&ended, "mine"], Some("s44")).unwrap();
    // The user picked it
    move_to_sprint(&mut db, &[&ended], None).unwrap();
    assert_eq!(row(&db, "mine").0, some("s44"));
}

#[test]
fn a_deleted_ticket_of_a_synced_sprint_comes_back_as_a_synced_one() {
    let mut db = workspace(&[43]);
    apply_at(&db, &[ticket(1, &[43], &[2])], NOW);
    let id = id_of(&db, 1);
    let delete = |db: &Connection| db.execute("UPDATE tickets SET deleted_at = 1", []).unwrap();
    delete(&db);
    apply_at(&db, &[ticket(1, &[43], &[2])], NOW);
    assert!(row(&db, &id).3);
    restore(&mut db, &id).unwrap();
    assert_eq!(row(&db, &id), (some("s43"), some("c2"), true, false));
    delete(&db);
    set_synced(&db, "sprints", "s43", false);
    restore(&mut db, &id).unwrap();
    assert_eq!(row(&db, &id), (some("s43"), some("c2"), false, false));
}
