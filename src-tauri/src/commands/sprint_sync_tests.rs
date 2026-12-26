//! The start and the stop of the synchronization of the tickets of a sprint, and the chantiers that it adds.

use serde_json::{json, Value};

use super::{tests::*, *};
use crate::{
    commands::{
        chantier_refresh::{save_page, suggestions},
        chantiers::tests::{self as chantiers_tests, group, setup as connected, Setup, NOW},
        planning,
        sprints::{self, tests::keep_gone},
        ticket_places::tests::{
            chantier as chantier_page, finished, id_of, others, place_of, row, set_sprint,
            set_synced, some, ticket as page_of, workspace,
        },
    },
    notion::{
        chantiers::tests::{database, page_json, schema_json as chantiers_schema_json},
        sprints::tests::sprint_id,
        tickets::tests::{
            chantier_id, in_sprints, schema_json, setup as tickets_setup, ticket_id, ticket_json,
            with_sprints,
        },
    },
    testing::{ok, FakeServer, Request, Response},
};

pub(in crate::commands) fn sprint(n: u32) -> SyncScope {
    SyncScope::Sprint {
        id: format!("s{n}"),
    }
}

/// As `workspace`, whatever the day of the test: 41 and 42 ended, 43 is the current one, and 44 and 45 are next.
pub(in crate::commands) fn timeless(synced: &[u32]) -> Connection {
    let db = workspace(synced);
    for (n, start, end) in [
        (41, "2000-01-01", "2000-01-02"),
        (42, "2000-01-03", "2000-01-04"),
        (43, "2000-01-05", "9999-01-01"),
        (44, "9999-01-02", "9999-01-03"),
        (45, "9999-01-04", "9999-01-05"),
    ] {
        db.execute(
            "UPDATE sprints SET start_day = ?2, end_day = ?3 WHERE id = 's' || ?1",
            (n, start, end),
        )
        .unwrap();
    }
    db
}

/// `tickets`, as read for the sprint `s<n>`, with these chantiers that the workspace doesn't have.
fn read_for(n: u32, tickets: Vec<FetchedTicket>, chantiers: &[u32]) -> ReadTickets {
    let read = |n: &u32| {
        (
            chantier_id(*n),
            Some(chantier_page(*n, &format!("Chantier {n}"))),
        )
    };
    ReadTickets {
        workspace_id: "w".into(),
        scope: sprint(n),
        page_id: sprint_id(n),
        setup: tickets_setup(),
        teams: None,
        tickets,
        others: Vec::new(),
        chantiers: chantiers.iter().map(read).collect(),
        statuses: TicketStatusesInfo::default(),
        pull_requests: PullRequests::default(),
        at: Timestamp::from_second(NOW - 60).unwrap(),
    }
}

pub(in crate::commands) fn start_sprint(
    db: &mut Connection,
    n: u32,
    tickets: Vec<FetchedTicket>,
    chantiers: &[u32],
) {
    start(db, &read_for(n, tickets, chantiers), &[], NOW).unwrap();
}

/// The page of the ticket `n`, in these sprints and in these chantiers.
pub(in crate::commands) fn raw(n: u32, sprints: &[u32], chantiers: &[u32]) -> Value {
    let mut page = in_sprints(ticket_json(n, &[]), sprints);
    page["properties"]["Chantiers"] = in_chantiers(chantiers);
    page
}

pub(in crate::commands) fn raw_chantier(n: u32) -> Value {
    page_json(chantier_id(n).as_str())
}

pub(in crate::commands) fn schema() -> Response {
    ok(with_sprints(schema_json()).to_string())
}

/// Reads the tickets of the sprint 43, as Notion gives `responses`, which must all be asked for.
async fn read_with(s: &Setup, responses: Vec<Response>) -> (Result<ReadTickets>, Vec<Request>) {
    let expected = responses.len();
    let server = FakeServer::serve(responses);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let read = read(&s.state, &notion, &s.secrets, all_of(sprint(43)), |_| {});
    let read = read.await;
    let requests = server.requests();
    assert_eq!(requests.len(), expected);
    (read, requests)
}

/// How many rows are in the tables that a start changes.
fn counts(db: &Connection) -> [i64; 3] {
    ["tickets", "chantiers", "sprint_ticket_checks"].map(|it| chantiers_tests::count(db, it))
}

#[test]
fn the_scope_comes_from_the_screens() {
    let read = |json: Value| serde_json::from_value::<SyncScope>(json).unwrap();
    assert_eq!(read(json!({ "kind": "sprint", "id": "s43" })), sprint(43));
    assert_eq!(
        read(json!({ "kind": "chantier", "id": "c1" })),
        chantier("c1")
    );
}

#[tokio::test]
async fn a_start_reads_the_tickets_of_everyone_then_adds_their_chantiers() {
    let s = connected(timeless(&[]));
    let mut mine = raw(2, &[43], &[9]);
    mine["properties"]["Assignee"]["people"] = json!([{ "object": "user", "id": "u7" }]);
    let responses = vec![
        schema(),
        group(vec![raw(1, &[42, 43], &[1]), mine, raw(3, &[43], &[])]),
        ok(raw_chantier(9).to_string()),
    ];
    let (read, requests) = read_with(&s, responses).await;
    let read = read.unwrap();
    let query: Value = serde_json::from_str(&requests[1].body).unwrap();
    let in_sprint =
        json!({ "property": "sP%3Fr", "relation": { "contains": sprint_id(43).as_str() } });
    assert_eq!(query["filter"], json!({ "or": [in_sprint] }));
    assert!(requests[2].path.contains(chantier_id(9).as_str()));

    let mut db = s.state.db().unwrap();
    let before = counts(&db);
    let ready = ready(&db, &read, Some("u7")).unwrap();
    assert_eq!((ready.count, ready.mine, ready.moving), (3, 1, 0));
    assert_eq!(ready.new_chantiers.len(), 1);
    assert_eq!(counts(&db), before);

    start(&mut db, &read, &[], NOW).unwrap();
    assert_eq!(place_of(&db, 1), Some((some("s43"), some("c1"))));
    assert_eq!(place_of(&db, 3), Some((some("s43"), None)));
    assert_eq!(others(&db), [(ready.new_chantiers[0].clone(), true)]);
    assert!(place_of(&db, 2).unwrap().1.is_some());
    assert!(!scope_page(&db, &chantier("c1")).unwrap().1);
    assert!(scope_page(&db, &sprint(43)).unwrap().1);
    assert_eq!(counts(&db)[2], 1);
}

#[tokio::test]
async fn many_unknown_chantiers_are_read_with_their_database() {
    let s = connected(timeless(&[]));
    let tickets = (1..=6).map(|n| raw(n, &[43], &[n + 10])).collect();
    let responses = vec![
        schema(),
        group(tickets),
        ok(chantiers_schema_json().to_string()),
        // One of them isn't there
        group((12..=20).map(raw_chantier).collect()),
    ];
    let read = read_with(&s, responses).await.0.unwrap();
    assert_eq!(read.chantiers.len(), 6);
    let mut db = s.state.db().unwrap();
    start(&mut db, &read, &[], NOW).unwrap();
    assert_eq!(others(&db).len(), 5);
    assert_eq!(place_of(&db, 1), Some((some("s43"), None)));
}

#[tokio::test]
async fn a_start_that_cannot_read_everything_changes_nothing() {
    let s = connected(timeless(&[]));
    let before = counts(&s.state.db().unwrap());
    let without = vec![ok(schema_json().to_string())];
    let error = read_with(&s, without).await.0.err().unwrap();
    assert!(error
        .to_string()
        .contains("The Tickets database has no relation to your sprints"));
    let broken = vec![
        schema(),
        group(vec![raw(1, &[43], &[9])]),
        (500, Vec::new(), "{}".into()),
    ];
    assert!(read_with(&s, broken).await.0.is_err());
    // An own sprint, or one that isn't in Notion anymore
    let db = s.state.db().unwrap();
    assert_eq!(counts(&db), before);
    db.execute(
        "INSERT INTO gone_sprint_pages (page_id) VALUES (?1)",
        [sprint_id(43).as_str()],
    )
    .unwrap();
    db.execute(
        "UPDATE sprints SET notion_page_id = NULL WHERE id = 's44'",
        [],
    )
    .unwrap();
    assert!(scope_page(&db, &sprint(43)).is_err() && scope_page(&db, &sprint(44)).is_err());
}

#[test]
fn a_start_moves_tickets_and_adopts_the_picked_ones() {
    let mut db = timeless(&[42]);
    set_synced(&db, "chantiers", "c1", true);
    start_sprint(
        &mut db,
        42,
        vec![
            page_of(1, &[42, 43], &[1]),
            finished(page_of(2, &[42, 43], &[])),
        ],
        &[],
    );
    insert_regular(&db, "picked", 3);
    insert_regular(&db, "left", 4);
    db.execute(
        "UPDATE tickets SET sprint_id = 's44', chantier_id = 'c2' WHERE id = 'picked'",
        [],
    )
    .unwrap();
    let pages = vec![
        page_of(1, &[42, 43], &[1]),
        finished(page_of(2, &[42, 43], &[])),
        page_of(3, &[43], &[]),
        page_of(4, &[43], &[]),
    ];
    let read = read_for(43, pages, &[]);
    let ready = ready(&db, &read, None).unwrap();
    assert_eq!((ready.finished, ready.moving, ready.elsewhere), (1, 1, 0));
    assert_eq!(ready.linked.len(), 2);
    start(&mut db, &read, &[picked("picked", 3)], NOW).unwrap();
    assert_eq!(place_of(&db, 1), Some((some("s43"), some("c1"))));
    assert_eq!(place_of(&db, 2), Some((some("s42"), None)));
    assert_eq!(id_of(&db, 3), "picked");
    // Notion tells its sprint and its chantier, and the rest stays
    assert_eq!(row(&db, "picked"), (some("s43"), None, true, false));
    let day: String = db
        .query_row("SELECT day FROM tickets WHERE id = 'picked'", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(day, "2026-12-22");
    assert_eq!(row(&db, "left"), (None, None, false, false));
    assert_eq!(place_of(&db, 4), Some((some("s43"), None)));
}

#[test]
fn a_stop_keeps_what_is_used_or_still_synced_and_a_start_brings_back_the_rest() {
    let mut db = timeless(&[]);
    set_synced(&db, "chantiers", "c1", true);
    let pages = || {
        vec![
            page_of(1, &[43], &[1]),
            page_of(2, &[43], &[8]),
            page_of(3, &[43], &[8]),
            page_of(4, &[43], &[9]),
            page_of(5, &[43, 44], &[]),
        ]
    };
    start_sprint(&mut db, 43, pages(), &[8, 9]);
    let ids = [1, 2, 3, 4, 5].map(|n| id_of(&db, n));
    let added = others(&db);
    assert_eq!(added.len(), 2);
    plan(&db, &ids[1]);
    let expected = stopped(3, 1, 1);
    assert_eq!(count_stop(&db, &sprint(43)).unwrap(), expected);
    assert_eq!(others(&db), added);
    assert_eq!(
        synced_tickets::stop(&db, &[sprint(43)], NOW).unwrap(),
        expected
    );
    assert_eq!(row(&db, &ids[0]), (some("s43"), some("c1"), true, false));
    let kept = row(&db, &ids[1]);
    assert_eq!((kept.0, kept.2, kept.3), (some("s43"), false, false));
    assert!(ids[2..].iter().all(|id| row(&db, id).3));
    // The one of the ticket that stays
    assert_eq!(others(&db), added[..1]);
    assert_eq!(counts(&db)[2], 0);

    start_sprint(&mut db, 43, pages(), &[9]);
    assert_eq!(others(&db), added);
    assert_eq!(
        [1, 3, 4, 5].map(|n| id_of(&db, n)),
        [0, 2, 3, 4].map(|i| ids[i].clone())
    );
    assert_eq!(chantiers_tests::count(&db, "chantiers"), 4);

    // Another synced sprint has some of them
    set_synced(&db, "sprints", "s44", true);
    assert_eq!(count_stop(&db, &sprint(43)).unwrap(), stopped(3, 0, 2));
    assert_eq!(count_stop(&db, &sprint(44)).unwrap(), stopped(0, 0, 1));
    // At once: their sprint isn't one that the user picked
    synced_tickets::stop_all(&db, NOW).unwrap();
    assert!(row(&db, &ids[0]).3 && row(&db, &ids[4]).3);
    assert!(others(&db).len() == 1 && synced_tickets::synced_scopes(&db).unwrap().is_empty());
}

#[test]
fn what_a_sprint_needs_stops_it_when_it_goes_away() {
    let gone = |db: &Connection| {
        db.execute(
            "INSERT INTO gone_sprint_pages (page_id) VALUES (?1)",
            [sprint_id(43).as_str()],
        )
        .unwrap();
    };
    let stops: [&dyn Fn(&mut Connection); 5] = [
        &|db| sprints::stop(db, NOW).unwrap(),
        &|db| chantiers::stop_database(db, NOW).unwrap(),
        &|db| {
            let mut other = tickets_setup();
            other.data_source_id = "7e2b9c40-5d1a-4f6e-8b3c-2a9d0e4f7c99".try_into().unwrap();
            set_setup(db, other, NOW).unwrap();
        },
        &|db| {
            gone(db);
            keep_gone(db, "s43");
        },
        &|db| {
            gone(db);
            planning::tests::stop_and_delete(db, "s43");
        },
    ];
    for (i, stop) in stops.into_iter().enumerate() {
        let mut db = timeless(&[]);
        start_sprint(
            &mut db,
            43,
            vec![page_of(1, &[43], &[9]), page_of(2, &[43], &[])],
            &[9],
        );
        let ids = [1, 2].map(|n| id_of(&db, n));
        plan(&db, &ids[1]);
        stop(&mut db);
        assert!(row(&db, &ids[0]).3, "{i}");
        assert_eq!(row(&db, &ids[1]), (some("s43"), None, false, false), "{i}");
        assert!(others(&db).is_empty());
        assert_eq!(counts(&db)[2], 0);
        let synced: i64 = db
            .query_row("SELECT SUM(sync_tickets) FROM sprints", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(synced, 0);
    }
}

#[test]
fn an_added_chantier_becomes_one_of_the_user() {
    let added_id = |db: &Connection| -> String {
        let query = "SELECT id FROM chantiers WHERE notion_page_id = ?1";
        db.query_row(query, [chantier_id(9).as_str()], |row| row.get(0))
            .unwrap()
    };
    let page = || chantier_page(9, "Nine");
    let changes: [&dyn Fn(&mut Connection); 5] = [
        &|db| chantiers::keep_added(db, &added_id(db), NOW).unwrap(),
        &|db| {
            let id = added_id(db);
            planning::tests::update_notes(db, &id, Some("Mine"));
        },
        &|db| {
            assert_eq!(
                chantiers_tests::import(db, vec![(page(), None)]).unwrap(),
                1
            )
        },
        &|db| {
            let id = added_id(db);
            let read = ReadTickets {
                scope: chantier(&id),
                page_id: chantier_id(9),
                ..read_for(43, vec![page_of(1, &[43], &[9])], &[])
            };
            start(db, &read, &[], NOW).unwrap();
        },
        // Linked to one that the user already had: it gets the tickets
        &|db| {
            chantiers_tests::insert_chantier(db, "own", "Own");
            let picked = vec![(page(), Some("own"))];
            assert_eq!(chantiers_tests::import(db, picked).unwrap(), 1);
            assert_eq!(place_of(db, 1), Some((some("s43"), some("own"))));
        },
    ];
    for change in changes {
        let mut db = timeless(&[]);
        start_sprint(&mut db, 43, vec![page_of(1, &[43], &[9])], &[9]);
        assert_eq!(others(&db), [("Chantier 9".to_string(), true)]);
        // Without other notes, nothing changes
        let id = added_id(&db);
        planning::tests::update_notes(&db, &id, None);
        assert!(others(&db)[0].1);
        change(&mut db);
        let after = others(&db);
        assert!(after.len() == 1 && !after[0].1, "{after:?}");
        // It stays, even without a ticket
        db.execute("UPDATE tickets SET deleted_at = 1", []).unwrap();
        chantiers::delete_empty_added(&db, NOW).unwrap();
        assert_eq!(others(&db), after);
    }
}

/// The chantiers that aren't deleted, but those of `workspace`: whether each is dismissed, and its number of tickets.
fn dismissals(db: &Connection) -> Vec<(bool, u32)> {
    let mut statement = db
        .prepare(
            "SELECT dismissed_at IS NOT NULL,
                 (SELECT COUNT(*) FROM tickets WHERE chantier_id = chantiers.id AND deleted_at IS NULL)
             FROM chantiers WHERE deleted_at IS NULL AND id NOT IN ('c1', 'c2') ORDER BY id",
        )
        .unwrap();
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
    rows.unwrap().collect::<rusqlite::Result<_>>().unwrap()
}

fn all_ids(db: &Connection) -> Vec<String> {
    let mut statement = db
        .prepare("SELECT id FROM chantiers WHERE id NOT IN ('c1', 'c2')")
        .unwrap();
    let ids = statement.query_map([], |row| row.get(0)).unwrap();
    ids.collect::<rusqlite::Result<_>>().unwrap()
}

#[test]
fn a_dismissed_chantier_keeps_its_tickets_and_stays_dismissed() {
    let mut db = timeless(&[]);
    chantiers_tests::insert_chantier(&db, "own", "Own");
    start_sprint(&mut db, 43, vec![page_of(1, &[43], &[9])], &[9]);
    let ids = all_ids(&db);
    let updated = |db: &Connection| -> Vec<(i64, Option<String>)> {
        let mut statement = db
            .prepare("SELECT updated_at, updated_by FROM chantiers ORDER BY id")
            .unwrap();
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
        rows.unwrap().collect::<rusqlite::Result<_>>().unwrap()
    };
    let before = updated(&db);
    // Not one of the user, even if asked
    chantiers::dismiss_added(&mut db, &ids, Some(NOW + 9)).unwrap();
    let mut dismissed = dismissals(&db);
    dismissed.sort();
    assert_eq!(dismissed, [(false, 0), (true, 1)]);
    assert_eq!(updated(&db), before);

    // Its page isn't suggested meanwhile
    save_page(&db, &database(), &chantier_page(9, "Nine"), NOW).unwrap();
    let suggested = |db: &Connection| {
        let found = suggestions(db, &database(), &Default::default()).unwrap();
        found.len()
    };
    assert_eq!(suggested(&db), 0);
    chantiers::dismiss_added(&mut db, &ids, None).unwrap();
    assert!(dismissals(&db)
        .iter()
        .all(|(is_dismissed, _)| !is_dismissed));
    assert_eq!(suggested(&db), 1);

    // todai deletes it without tickets, then a ticket brings it back
    chantiers::dismiss_added(&mut db, &ids, Some(NOW)).unwrap();
    let ticket = id_of(&db, 1);
    let delete = |deleted: &str| {
        let query = format!("UPDATE tickets SET deleted_at = {deleted} WHERE id = ?1");
        db.execute(&query, [&ticket]).unwrap();
    };
    delete("1");
    chantiers::delete_empty_added(&db, NOW).unwrap();
    assert_eq!(dismissals(&db), [(false, 0)]);
    chantiers::add_from_sprint(&db, chantier_page(9, "Nine"), NOW).unwrap();
    delete("NULL");
    let mut dismissed = dismissals(&db);
    dismissed.sort();
    assert_eq!(dismissed, [(false, 0), (true, 1)]);
}

#[test]
fn a_dismissed_chantier_comes_back_once_the_user_takes_it() {
    type Change<'a> = &'a dyn Fn(&mut Connection, &str);
    let changes: [Change; 5] = [
        &|db, id| chantiers::keep_added(db, id, NOW).unwrap(),
        &|db, id| planning::tests::update_notes(db, id, Some("Mine")),
        &|db, _| {
            let picked = vec![(chantier_page(9, "Nine"), None)];
            assert_eq!(chantiers_tests::import(db, picked).unwrap(), 1);
        },
        &|db, id| {
            let read = ReadTickets {
                scope: chantier(id),
                page_id: chantier_id(9),
                ..read_for(43, vec![page_of(1, &[43], &[9])], &[])
            };
            start(db, &read, &[], NOW).unwrap();
        },
        // todai deleted it meanwhile
        &|db, _| {
            db.execute("UPDATE tickets SET deleted_at = 1", []).unwrap();
            chantiers::delete_empty_added(db, NOW).unwrap();
            let picked = vec![(chantier_page(9, "Nine"), None)];
            assert_eq!(chantiers_tests::import(db, picked).unwrap(), 1);
            db.execute("UPDATE tickets SET deleted_at = NULL", [])
                .unwrap();
        },
    ];
    for (i, change) in changes.into_iter().enumerate() {
        let mut db = timeless(&[]);
        start_sprint(&mut db, 43, vec![page_of(1, &[43], &[9])], &[9]);
        let ids = all_ids(&db);
        chantiers::dismiss_added(&mut db, &ids, Some(NOW)).unwrap();
        // Without other notes, nothing changes
        planning::tests::update_notes(&db, &ids[0], None);
        assert_eq!(dismissals(&db), [(true, 1)]);
        change(&mut db, &ids[0]);
        assert_eq!(dismissals(&db), [(false, 1)], "{i}");
        assert!(!others(&db)[0].1, "{i}");
    }
}

#[test]
fn an_added_chantier_can_be_suggested_until_the_user_has_it() {
    let mut db = timeless(&[]);
    start_sprint(&mut db, 43, vec![page_of(1, &[43], &[9])], &[9]);
    let page = chantier_page(9, "Nine");
    save_page(&db, &database(), &page, NOW).unwrap();
    let suggested = |db: &Connection| suggestions(db, &database(), &Default::default()).unwrap();
    assert_eq!(suggested(&db), std::slice::from_ref(&page));
    chantiers_tests::import(&mut db, vec![(page, None)]).unwrap();
    assert!(suggested(&db).is_empty());
}

#[tokio::test]
async fn an_added_chantier_can_be_picked_in_the_import_window() {
    let mut db = timeless(&[]);
    start_sprint(&mut db, 43, vec![page_of(1, &[43], &[9])], &[9]);
    let s = connected(db);
    let server = FakeServer::serve(vec![
        ok(chantiers_schema_json().to_string()),
        group(vec![raw_chantier(9), raw_chantier(1)]),
    ]);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let found = chantiers_tests::list_imported(&s, &notion).await;
    assert_eq!(found, [false, true]);
}

#[test]
fn a_deleted_ticket_of_a_sprint_is_restored() {
    let mut db = timeless(&[]);
    start_sprint(
        &mut db,
        43,
        vec![page_of(1, &[43], &[]), page_of(2, &[43], &[])],
        &[],
    );
    set_sprint(&db, 2, Some("s44"));
    db.execute("UPDATE tickets SET deleted_at = 1", []).unwrap();
    let read = read_for(
        43,
        vec![page_of(1, &[43], &[]), page_of(2, &[43], &[])],
        &[],
    );
    assert_eq!(ready(&db, &read, None).unwrap().deleted, 2);
    assert!(restore(&mut db, &sprint(44), NOW).is_err());
    // Also the one that the user moved, as Notion has it in this sprint
    assert_eq!(restore(&mut db, &sprint(43), NOW).unwrap(), 2);
    assert_eq!(place_of(&db, 1), Some((some("s43"), None)));
    assert_eq!(ticket_id(1).as_str().len(), 32);
}
