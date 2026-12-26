use std::time::{Duration, Instant};

use serde_json::json;

use super::*;
use crate::commands::ticket_statuses::tests::{cancel, option, save_with_dates, with_release};

/// Tuesday 15 December 2026 at noon, in UTC.
const NOW: &str = "2026-12-15T12:00:00Z";

fn at(time: &str) -> Timestamp {
    time.parse().unwrap()
}

/// With the columns "Date doing", "Date CHECK" and "Date PROD", and with the sprint `s`, recorded since 100.
fn workspace() -> Connection {
    let (db, setup) = with_release();
    let statuses = [
        option("doing", "Doing"),
        option("stable", "STABLE"),
        option("check", "PREPROD CHECK"),
        option("prod", "PROD"),
        option("dropped", "Dropped"),
    ];
    let columns = ["Date doing", "Date CHECK", "Date PROD"];
    save_with_dates(&db, &setup, &statuses, &columns).unwrap();
    cancel(&db, &["dropped"]);
    db.execute_batch(
        "INSERT INTO sprints (id, name, start_day, end_day, created_at, updated_at)
         VALUES ('s', 'S', '2026-12-07', '2026-12-20', 0, 0);
         UPDATE scope_records SET started_at = 100;",
    )
    .unwrap();
    db
}

fn sprint() -> SyncScope {
    SyncScope::Sprint { id: "s".into() }
}

/// A ticket of the sprint, completed in todai at `completed_at`.
fn insert(db: &Connection, id: &str, completed_at: Option<&str>) {
    db.execute(
        "INSERT INTO tickets (id, title, sprint_id, position, created_at, updated_at, started_at, completed_at)
         VALUES (?1, ?1, 's', '80', 50, 200, 150, ?2)",
        (id, completed_at.map(|time| at(time).as_second())),
    )
    .unwrap();
}

/// Syncs the ticket `id` with a page in `status`, last edited on 14 December, with these `dates` by column.
fn sync(db: &Connection, id: &str, status: &str, dates: &[(&str, &str)]) {
    let dates: HashMap<_, _> = dates.iter().copied().collect();
    let snapshot = json!({
        "v": 1,
        "data": {
            "type": "notion_page",
            "title": id,
            "uniqueId": { "prefix": "TOD", "number": 31 },
            "status": { "name": status, "color": "blue" },
            "assignees": ["Nora Lind"],
            "tags": [],
            "lastEditedAt": "2026-12-14T09:00:00Z",
            "inTrash": false,
            "synced": { "personIds": [], "hasProgress": true, "dates": dates },
        },
    });
    db.execute(
        "INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, snapshot, created_at)
         VALUES (?1, ?1, 'https://www.notion.so/x', 'notion', printf('%032s', ?1), ?2, 0)",
        (id, snapshot.to_string()),
    )
    .unwrap();
    db.execute(
        "UPDATE tickets SET notion_page_id = printf('%032s', ?1) WHERE id = ?1",
        [id],
    )
    .unwrap();
}

fn chart_in(db: &Connection, time_zone: &str) -> PlanningChart {
    let time_zone = TimeZone::get(time_zone).unwrap();
    planning_chart(db, &sprint(), at(NOW), &time_zone).unwrap()
}

fn chart(db: &Connection) -> HashMap<String, ChartTicket> {
    let tickets = chart_in(db, "UTC").tickets.into_iter();
    tickets.map(|it| (it.id.clone(), it)).collect()
}

#[test]
fn a_ticket_is_completed_when_its_finished_status_tells() {
    let db = workspace();
    let in_todai = "2026-12-14T09:00:00Z";
    for (id, status, dates) in [
        ("dated", "PROD", &[("Date PROD", "2026-12-10")][..]),
        ("undated", "PROD", &[("Date doing", "2026-12-10")]),
        ("future", "PROD", &[("Date PROD", "2026-12-16")]),
        ("incorrect", "PROD", &[("Date PROD", "soon")]),
        // Completed in todai before its release
        ("earlier", "Doing", &[("Date PROD", "2026-12-01")]),
        ("dropped", "Dropped", &[("Date PROD", "2026-12-10")]),
    ] {
        insert(&db, id, Some(in_todai));
        sync(&db, id, status, dates);
    }
    insert(&db, "regular", Some(in_todai));
    insert(&db, "left", None);
    sync(&db, "left", "Doing", &[("Date PROD", "2026-12-10")]);

    let tickets = chart(&db);
    let completed = |id: &str| tickets[id].completed_at;
    assert_eq!(completed("dated"), Some(at("2026-12-10T00:00:00Z")));
    for id in ["undated", "future", "incorrect", "earlier", "regular"] {
        assert_eq!(completed(id), Some(at(in_todai)), "{id}");
    }
    assert_eq!((completed("dropped"), completed("left")), (None, None));
    assert_eq!(tickets["dropped"].state, ProgressState::Cancelled);

    // What the team shares stays as it was
    let changed: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM tickets WHERE completed_at <> ?1",
            [at(in_todai).as_second()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(changed, 0);
}

#[test]
fn a_ticket_is_almost_done_from_the_first_of_these_statuses() {
    let db = workspace();
    let check = ("Date CHECK", "2026-12-09");
    insert(&db, "dated", None);
    sync(&db, "dated", "STABLE", &[check]);
    insert(&db, "undated", None);
    sync(&db, "undated", "STABLE", &[]);
    insert(&db, "back", None);
    sync(&db, "back", "Doing", &[check]);
    for (id, dates) in [
        ("released", &[check, ("Date PROD", "2026-12-10")][..]),
        ("checked after", &[check, ("Date PROD", "2026-12-08")]),
        ("unchecked", &[("Date PROD", "2026-12-10")]),
    ] {
        insert(&db, id, Some("2026-12-14T09:00:00Z"));
        sync(&db, id, "PROD", dates);
    }
    let tickets = chart(&db);
    let day = |id: &str| {
        let time = tickets[id].almost_done_at?.to_string();
        Some(time[..10].to_string())
    };
    let some = |day: &str| Some(day.to_string());
    assert_eq!(day("dated"), some("2026-12-09"));
    // Its last edit
    assert_eq!(day("undated"), some("2026-12-14"));
    assert_eq!(day("back"), None);
    assert_eq!(day("released"), some("2026-12-09"));
    assert_eq!(day("checked after"), some("2026-12-08"));
    assert_eq!(day("unchecked"), some("2026-12-10"));
}

#[test]
fn a_day_starts_where_the_user_is() {
    let db = workspace();
    insert(&db, "day", None);
    sync(&db, "day", "Doing", &[("Date doing", "2026-12-10")]);
    insert(&db, "time", None);
    let time = "2026-12-10T23:30:00.000+01:00";
    sync(&db, "time", "Doing", &[("Date doing", time)]);
    // Before the clocks change
    insert(&db, "summer", None);
    sync(&db, "summer", "Doing", &[("Date doing", "2026-10-25")]);
    // Today there already, but not here
    insert(&db, "tomorrow", None);
    sync(&db, "tomorrow", "Doing", &[("Date doing", "2026-12-16")]);
    let dates = |time_zone: &str| {
        let tickets = chart_in(&db, time_zone).tickets;
        let mut dates: Vec<_> = tickets
            .into_iter()
            .map(|it| (it.id, it.dates.first().map(|date| date.got_at.to_string())))
            .collect();
        dates.sort();
        dates.into_iter().map(|it| it.1).collect::<Vec<_>>()
    };
    let some = |time: &str| Some(time.to_string());
    let time = some("2026-12-10T22:30:00Z");
    assert_eq!(
        dates("Europe/Paris"),
        [
            some("2026-12-09T23:00:00Z"),
            some("2026-10-24T22:00:00Z"),
            time.clone(),
            None
        ]
    );
    assert_eq!(
        dates("Pacific/Kiritimati"),
        [
            some("2026-12-09T10:00:00Z"),
            some("2026-10-24T10:00:00Z"),
            time,
            some("2026-12-15T10:00:00Z")
        ]
    );
}

#[test]
fn those_that_left_are_there_with_their_stays() {
    let db = workspace();
    for id in ["here", "moved", "deleted"] {
        insert(&db, id, None);
    }
    db.execute_batch(
        "INSERT INTO tickets (id, title, position, created_at, updated_at) VALUES ('other', 'O', '80', 0, 0);
         UPDATE tickets SET sprint_id = NULL, updated_at = 300 WHERE id = 'moved';
         UPDATE tickets SET deleted_at = 400, updated_at = 400 WHERE id = 'deleted';
         UPDATE tickets SET sprint_id = NULL, updated_at = 500 WHERE id = 'here';
         UPDATE tickets SET sprint_id = 's', updated_at = 600 WHERE id = 'here';",
    )
    .unwrap();
    let second = |second: i64| Timestamp::from_second(second).unwrap();
    let stay = |from: i64, to: Option<i64>| Stay {
        joined_at: Some(second(from)),
        left_at: to.map(second),
    };
    let chart = chart_in(&db, "UTC");
    assert_eq!(chart.recorded_at, second(100));
    let found: Vec<_> = chart
        .tickets
        .iter()
        .map(|it| (&*it.id, it.is_here, it.stays.clone()))
        .collect();
    assert_eq!(
        found,
        [
            ("here", true, vec![stay(200, Some(500)), stay(600, None)]),
            ("deleted", false, vec![stay(200, Some(400))]),
            ("moved", false, vec![stay(200, Some(300))]),
        ]
    );
}

#[test]
fn tells_what_a_ticket_is() {
    let db = workspace();
    insert(&db, "t", None);
    sync(&db, "t", "Doing", &[]);
    db.execute(
        "UPDATE tickets SET estimate = 5, estimate_unit = 'points' WHERE id = 't'",
        [],
    )
    .unwrap();
    insert(&db, "regular", None);
    db.execute(
        "UPDATE tickets SET assignee = 'yuki-halloran', estimate = 30, estimate_unit = 'minutes' WHERE id = 'regular'",
        [],
    )
    .unwrap();
    let tickets = chart(&db);
    let ticket = &tickets["t"];
    assert_eq!(ticket.notion_id.as_deref(), Some("TOD-31"));
    assert_eq!(ticket.people, ["Nora Lind"]);
    assert_eq!(ticket.status_id.as_deref(), Some("doing"));
    assert_eq!((ticket.weight, ticket.is_synced), (Some(5), true));
    assert_eq!(ticket.state, ProgressState::Started);
    let regular = &tickets["regular"];
    assert_eq!(regular.people, ["yuki-halloran"]);
    assert_eq!((regular.weight, regular.is_synced), (None, false));
    assert_eq!((&regular.notion_id, &regular.status_id), (&None, &None));
}

#[test]
fn an_unknown_or_deleted_one_has_no_chart() {
    let db = workspace();
    let chart = |scope: SyncScope| planning_chart(&db, &scope, at(NOW), &TimeZone::UTC);
    assert!(chart(SyncScope::Chantier { id: "c1".into() }).is_ok());
    assert!(chart(SyncScope::Chantier { id: "s".into() }).is_err());
    db.execute("UPDATE sprints SET deleted_at = 1", []).unwrap();
    assert!(chart(sprint()).is_err());
}

/// To run alone: `cargo test planning_chart -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement"]
fn a_large_sprint_is_read_in_time() {
    let db = workspace();
    db.execute_batch("BEGIN").unwrap();
    for index in 0..6_000 {
        let id = format!("ticket-{index}");
        insert(&db, &id, (index % 3 == 0).then_some("2026-12-14T09:00:00Z"));
        let dates = [
            ("Date doing", "2026-12-08"),
            ("Date CHECK", "2026-12-09"),
            ("Date PROD", "2026-12-10"),
        ];
        let status = ["PROD", "Doing", "STABLE"][index % 3];
        sync(&db, &id, status, &dates);
    }
    // Most of the workspace is in other sprints
    db.execute_batch("UPDATE tickets SET sprint_id = 'other' WHERE rowid % 6 <> 0; COMMIT")
        .unwrap();
    db.execute(
        "DELETE FROM ticket_stays WHERE group_id = 's' AND left_at IS NOT NULL",
        [],
    )
    .unwrap();
    let read = || {
        let timer = Instant::now();
        let chart = chart_in(&db, "Europe/Paris");
        let read = timer.elapsed();
        let size = serde_json::to_string(&chart).unwrap().len();
        (timer.elapsed(), read, chart.tickets.len(), size)
    };
    let (elapsed, read, count, size) = (0..15).map(|_| read()).min().unwrap();
    println!("{count} tickets in {elapsed:?}, {size} bytes, {read:?} to read them");
    assert_eq!(count, 1_000);
    assert!(read < Duration::from_millis(50), "{read:?}");
}
