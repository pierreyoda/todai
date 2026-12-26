use std::time::{Duration, Instant};

use rusqlite::Connection;
use serde_json::json;

use super::*;
use crate::{
    commands::{
        chantiers::tests::{group, setup as connected, NOW},
        synced_tickets,
        ticket_places::tests::{id_of, ticket},
        ticket_refresh::tests::{broken, read, refresh_scope, DAY, MINUTE},
        ticket_sync::sprint_tests::{raw, schema, sprint, start_sprint, timeless},
    },
    database::{open_test_database, WORKSPACE},
    notion::{setup, tickets::tests::setup as tickets_setup},
    team::{
        files::{Login, TeamFile},
        store,
    },
    testing::ok,
};

/// `(ticket, kind, group, joined, left)`, from when they were recorded.
type Stay = (String, String, String, Option<i64>, Option<i64>);

fn stays(db: &Connection) -> Vec<Stay> {
    db.prepare(
        "SELECT ticket_id, kind, group_id, joined_at, left_at FROM ticket_stays ORDER BY joined_at, kind DESC, rowid",
    )
    .unwrap()
    .query_map([], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        ))
    })
    .unwrap()
    .map(|row| row.unwrap())
    .collect()
}

fn stay(
    ticket: &str,
    kind: &str,
    group: &str,
    joined: impl Into<Option<i64>>,
    left: impl Into<Option<i64>>,
) -> Stay {
    (
        ticket.into(),
        kind.into(),
        group.into(),
        joined.into(),
        left.into(),
    )
}

/// `(started_at, is_read)`.
fn record(db: &Connection, scope: &SyncScope) -> (i64, bool) {
    db.query_row(
        "SELECT started_at, is_read FROM scope_records WHERE kind = ?1 AND group_id = ?2",
        [scope.record_kind(), scope.id()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap()
}

/// As if the record of everything started at `at`, instead of at the time of the test.
fn started(db: &Connection, at: i64) {
    db.execute("UPDATE scope_records SET started_at = ?1", [at])
        .unwrap();
}

/// The sprints `a` and `b`, and the chantier `c`, recorded since 100.
fn workspace() -> Connection {
    let db = open_test_database(&WORKSPACE);
    db.execute_batch(
        "INSERT INTO sprints (id, name, start_day, end_day, created_at, updated_at)
         VALUES ('a', 'A', '2026-12-01', '2026-12-14', 0, 0), ('b', 'B', '2026-12-15', '2026-12-28', 0, 0);
         INSERT INTO chantiers (id, name, color, created_at, updated_at) VALUES ('c', 'C', 0, 0, 0);",
    )
    .unwrap();
    started(&db, 100);
    db
}

fn insert(db: &Connection, id: &str, sprint: Option<&str>, chantier: Option<&str>, at: i64) {
    db.execute(
        "INSERT INTO tickets (id, title, sprint_id, chantier_id, position, created_at, updated_at)
         VALUES (?1, ?1, ?2, ?3, '80', ?4, ?4)",
        (id, sprint, chantier, at),
    )
    .unwrap();
}

fn update(db: &Connection, set: &str, at: i64) {
    db.execute(&format!("UPDATE tickets SET {set}, updated_at = ?1"), [at])
        .unwrap();
}

#[test]
fn a_ticket_enters_and_leaves() {
    let db = workspace();
    insert(&db, "t", Some("a"), None, 200);
    update(&db, "title = 'Other', sprint_id = 'a'", 210);
    assert_eq!(stays(&db), [stay("t", "sprint", "a", 200, None)]);
    update(&db, "sprint_id = 'b', chantier_id = 'c'", 300);
    update(&db, "sprint_id = NULL", 400);
    assert_eq!(
        stays(&db),
        [
            stay("t", "sprint", "a", 200, 300),
            stay("t", "sprint", "b", 300, 400),
            stay("t", "chantier", "c", 300, None),
        ]
    );
}

#[test]
fn a_deleted_ticket_leaves_until_it_is_restored() {
    let db = workspace();
    insert(&db, "t", Some("a"), Some("c"), 200);
    update(&db, "deleted_at = 300", 300);
    update(&db, "deleted_at = 301, sprint_id = 'b'", 301);
    update(&db, "deleted_at = NULL", 400);
    assert_eq!(
        stays(&db),
        [
            stay("t", "sprint", "a", 200, 300),
            stay("t", "chantier", "c", 200, 300),
            stay("t", "sprint", "b", 400, None),
            stay("t", "chantier", "c", 400, None),
        ]
    );
    // Once emptied from the trash
    db.execute("DELETE FROM tickets", []).unwrap();
    assert_eq!(stays(&db), []);
}

#[test]
fn a_stay_from_before_the_record_has_no_start_and_none_ends_before_it() {
    let db = workspace();
    insert(&db, "before", Some("a"), None, 100);
    insert(&db, "after", Some("a"), None, 200);
    // By the clock of a teammate who's late
    update(&db, "sprint_id = NULL", 150);
    assert_eq!(
        stays(&db),
        [
            stay("before", "sprint", "a", None, 150),
            stay("after", "sprint", "a", 200, 200),
        ]
    );
}

#[test]
fn a_change_from_the_team_is_recorded_as_its_author_did_it() {
    let db = open_test_database(&WORKSPACE);
    let id = "0198c1f0-0000-7000-8000-000000000001";
    let sprint = "0198c1f0-0000-7000-8000-000000000002";
    db.execute(
        "INSERT INTO sprints (id, name, start_day, end_day, created_at, updated_at)
         VALUES (?1, 'A', '2026-12-01', '2026-12-14', 0, 0)",
        [sprint],
    )
    .unwrap();
    started(&db, 100);
    insert(&db, id, Some(sprint), None, 200);
    let me: Login = "octocat".try_into().unwrap();
    let files = store::load(&db, &me).unwrap();
    let is_ticket = |file: &TeamFile| matches!(file, TeamFile::Ticket(_));
    let file = files.into_iter().find(is_ticket).unwrap();
    let mut fields = file.fields().unwrap();
    fields.insert("sprintId".into(), json!(null));
    fields.insert("updatedAt".into(), json!("1970-01-01T00:05:00Z"));
    let file = TeamFile::from_fields(&file.path(), fields).unwrap();
    for _ in 0..2 {
        store::save(&db, &file, &me).unwrap();
        assert_eq!(stays(&db), [stay(id, "sprint", sprint, 200, 300)]);
    }
}

#[test]
fn the_first_read_of_a_sprint_adds_nothing_to_its_scope() {
    let mut db = timeless(&[]);
    started(&db, 5);
    start_sprint(
        &mut db,
        43,
        vec![ticket(1, &[43], &[1]), ticket(2, &[43], &[])],
        &[],
    );
    assert_eq!(record(&db, &sprint(43)), (NOW, true));
    let ids = [1, 2].map(|n| id_of(&db, n));
    let first = [
        stay(&ids[0], "sprint", "s43", None, None),
        // New to todai: since when it's there isn't known either
        stay(&ids[0], "chantier", "c1", None, None),
        stay(&ids[1], "sprint", "s43", None, None),
    ];
    let mut found = stays(&db);
    found.sort_by_key(|it| (it.0 != ids[0], it.1 == "chantier"));
    assert_eq!(found, first);

    // Synced again later, they're all in it at once again, but as they were
    synced_tickets::stop(&db, &[sprint(43)], NOW + 5).unwrap();
    assert!(!record(&db, &sprint(43)).1);
    start_sprint(&mut db, 43, vec![ticket(1, &[43], &[1])], &[]);
    let found: Vec<_> = stays(&db)
        .into_iter()
        .filter(|it| it.0 == ids[0] && it.1 == "sprint")
        .collect();
    assert_eq!(found, [stay(&ids[0], "sprint", "s43", None, None)]);
}

#[tokio::test]
async fn what_notion_changes_next_is_recorded() {
    let mut db = timeless(&[]);
    start_sprint(&mut db, 43, vec![ticket(1, &[43], &[])], &[]);
    let s = connected(db);
    let added = vec![schema(), group(vec![raw(2, &[43], &[])])];
    let later = NOW + 5 * MINUTE;
    let (outcome, _) = refresh_scope(&s, &sprint(43), added, false, later).await;
    assert_eq!(outcome, read());
    let db = s.state.db().unwrap();
    assert_eq!(
        stays(&db),
        [
            stay(&id_of(&db, 1), "sprint", "s43", None, None),
            stay(&id_of(&db, 2), "sprint", "s43", later, None),
        ]
    );
    drop(db);
    // Nor does a full read start the record again
    let all = || group(vec![raw(1, &[43], &[]), raw(2, &[43], &[])]);
    refresh_scope(&s, &sprint(43), vec![schema(), all()], true, NOW + DAY).await;
    assert_eq!(record(&s.state.db().unwrap(), &sprint(43)), (NOW, true));
}

#[tokio::test]
async fn a_sprint_synced_by_a_teammate_is_recorded_from_its_first_complete_read() {
    let db = timeless(&[43]);
    setup::save_tickets(&db, Some(&tickets_setup()), 0).unwrap();
    started(&db, 5);
    let s = connected(db);
    // Notion stops after the first group
    let first = json!({ "results": [raw(1, &[43], &[])], "has_more": true, "next_cursor": "c" });
    let failed = vec![schema(), ok(first.to_string()), broken()];
    refresh_scope(&s, &sprint(43), failed, true, NOW - DAY).await;
    assert_eq!(record(&s.state.db().unwrap(), &sprint(43)), (5, false));
    let all = vec![schema(), group(vec![raw(1, &[43], &[])])];
    refresh_scope(&s, &sprint(43), all, true, NOW).await;
    let db = s.state.db().unwrap();
    assert_eq!(record(&db, &sprint(43)), (NOW, true));
    assert_eq!(
        stays(&db),
        [stay(&id_of(&db, 1), "sprint", "s43", None, None)]
    );
}

/// To run alone: `cargo test scope_history -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement"]
fn the_record_adds_little_to_a_synchronization() {
    let measure = |is_recorded: bool| -> Duration {
        let mut db = timeless(&[]);
        if !is_recorded {
            db.execute_batch(
                "DROP TRIGGER ticket_stays_insert; DROP TRIGGER ticket_stays_sprint_update;
                 DROP TRIGGER ticket_stays_chantier_update;",
            )
            .unwrap();
        }
        let tickets = (1..=1_000).map(|n| ticket(n, &[43], &[1])).collect();
        let timer = Instant::now();
        start_sprint(&mut db, 43, tickets, &[]);
        timer.elapsed()
    };
    let mut times = [Vec::new(), Vec::new()];
    for _ in 0..7 {
        for (index, is_recorded) in [false, true].into_iter().enumerate() {
            times[index].push(measure(is_recorded));
        }
    }
    let [without, with] = times.map(|times| times.into_iter().min().unwrap());
    println!("{without:?} without, {with:?} with");
    assert!(with < without.mul_f64(1.1), "{with:?} after {without:?}");
}
