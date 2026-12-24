//! The checks of the synced tickets of a sprint: they also depend on its days.

use serde_json::{json, Value};

use super::{
    tests::{at, broken, fetched, missing, read, refresh_scope, DAY, MINUTE},
    *,
};
use crate::{
    commands::{
        chantiers::tests::{group, setup as connected, Setup, NOW},
        ticket_places::tests::{id_of, others, place_of, some, ticket},
        ticket_sync::{
            sprint_tests::{raw, raw_chantier, schema, sprint, start_sprint, timeless},
            team_tests::{
                connected_as_me, in_sprint, raw_of, schema as schema_with_teams, teams, ME,
            },
            tests::plan,
        },
    },
    notion::{chantiers::tests::schema_json as chantiers_schema_json, sprints::tests::sprint_id},
    testing::{ok, Request, Response},
};

/// A workspace where the tickets 1 to `count` of the sprint 43, the current one, were synced a minute before `NOW`.
fn synced(count: u32) -> Setup {
    let mut db = timeless(&[]);
    let tickets = (1..=count).map(|n| ticket(n, &[43], &[])).collect();
    start_sprint(&mut db, 43, tickets, &[]);
    connected(db)
}

/// The day of `NOW`, `days` later.
fn day(days: i64) -> String {
    day_at(at(NOW + days * DAY)).unwrap().raw
}

fn set_days(s: &Setup, n: u32, start: &str, end: &str) {
    let db = s.state.db().unwrap();
    let query = "UPDATE sprints SET start_day = ?2, end_day = ?3 WHERE id = 's' || ?1";
    db.execute(query, (n, start, end)).unwrap();
}

async fn refresh(
    s: &Setup,
    responses: Vec<Response>,
    force: bool,
    now: i64,
) -> (TicketsRefresh, Vec<Request>) {
    refresh_scope(s, &sprint(43), responses, force, now).await
}

fn is_full(requests: &[Request]) -> bool {
    let query: Value = serde_json::from_str(&requests[1].body).unwrap();
    !query.to_string().contains("last_edited_time\":{")
}

/// Where it stands at the end of the `days`th day from `NOW`.
fn status(s: &Setup, n: u32, days: i64) -> TicketSyncStatus {
    let today = day(days).try_into().unwrap();
    ticket_sync(&s.state.db().unwrap(), &sprint(n), &today).unwrap()
}

#[tokio::test]
async fn a_quick_check_reads_what_changed_with_the_new_chantiers() {
    let s = synced(2);
    assert_eq!(
        refresh(&s, vec![], false, NOW).await.0,
        TicketsRefresh::default()
    );
    let responses = vec![
        schema(),
        group(vec![raw(2, &[43], &[1]), raw(3, &[43], &[9])]),
        ok(raw_chantier(9).to_string()),
    ];
    let now = NOW + 5 * MINUTE;
    let (outcome, requests) = refresh(&s, responses, false, now).await;
    assert_eq!(outcome, read());
    let query: Value = serde_json::from_str(&requests[1].body).unwrap();
    let conditions = &query["filter"]["and"];
    let page_id = sprint_id(43);
    assert_eq!(
        conditions[0]["or"][0]["relation"]["contains"],
        page_id.as_str()
    );
    let since = at(NOW - 2 * MINUTE).to_string();
    assert_eq!(conditions[1]["last_edited_time"]["on_or_after"], since);

    let db = s.state.db().unwrap();
    assert_eq!(place_of(&db, 2), Some((some("s43"), some("c1"))));
    let added = others(&db);
    assert!(added.len() == 1 && added[0].1);
    let (sprint_id, chantier_id) = place_of(&db, 3).unwrap();
    assert!(sprint_id == some("s43") && chantier_id.is_some());
    drop(db);
    assert_eq!(fetched(&s), [Some(now); 3]);

    // Its last ticket leaves it: it goes away at the next full check
    let none = vec![schema(), group(vec![raw(3, &[43], &[])])];
    refresh(&s, none, false, NOW + 10 * MINUTE).await;
    assert_eq!(others(&s.state.db().unwrap()), added);
    let all = |n: u32| (1..=n).map(|n| raw(n, &[43], &[])).collect();
    let stopped = vec![schema(), group(all(2)), broken()];
    let (outcome, _) = refresh(&s, stopped, true, NOW + 11 * MINUTE).await;
    assert!(outcome.is_read && outcome.problem.is_some());
    assert_eq!(others(&s.state.db().unwrap()), added);
    refresh(&s, vec![schema(), group(all(3))], false, NOW + 12 * MINUTE).await;
    assert!(others(&s.state.db().unwrap()).is_empty());
}

#[tokio::test]
async fn an_unread_chantier_leaves_its_ticket_without_one_until_the_next_check() {
    let s = synced(1);
    let responses = || {
        let tickets = (1..=6).map(|n| raw(n, &[43], &[n + 10])).collect();
        vec![schema(), group(tickets)]
    };
    let mut stopped = responses();
    stopped.push(broken());
    let (outcome, _) = refresh(&s, stopped, true, NOW).await;
    assert!(outcome.is_read && outcome.problem.is_some());
    assert_eq!(
        place_of(&s.state.db().unwrap(), 6),
        Some((some("s43"), None))
    );

    let mut all = responses();
    all.push(ok(chantiers_schema_json().to_string()));
    all.push(group((11..=16).map(raw_chantier).collect()));
    let (outcome, _) = refresh(&s, all, false, NOW + MINUTE).await;
    assert_eq!(outcome, read());
    let db = s.state.db().unwrap();
    assert_eq!(others(&db).len(), 6);
    assert!((1..=6).all(|n| place_of(&db, n).unwrap().1.is_some()));
}

#[tokio::test]
async fn everything_is_read_once_it_starts_then_once_it_ends() {
    let s = synced(1);
    set_days(&s, 43, &day(1), &day(2));
    let changed = || vec![schema(), group(vec![])];
    let all = || vec![schema(), group(vec![raw(1, &[43], &[])])];
    let (_, requests) = refresh(&s, changed(), false, NOW + 10 * MINUTE).await;
    assert!(!is_full(&requests));
    // Not yet a day later
    let (_, requests) = refresh(&s, all(), false, NOW + DAY - 10 * MINUTE).await;
    assert!(is_full(&requests));
    let (_, requests) = refresh(&s, changed(), false, NOW + DAY).await;
    assert!(!is_full(&requests));

    let ended = NOW + 3 * DAY;
    assert!(!status(&s, 43, 3).is_over);
    let (_, requests) = refresh(&s, all(), false, ended).await;
    assert!(is_full(&requests));
    let over = status(&s, 43, 3);
    assert!(over.is_over && over.is_on && over.checked_at == Some(at(ended)));
    for later in [ended + 5 * MINUTE, ended + 10 * DAY] {
        let (outcome, _) = refresh(&s, vec![], false, later).await;
        assert_eq!(outcome, TicketsRefresh::default());
    }
    let (_, requests) = refresh(&s, all(), true, ended + DAY).await;
    assert!(is_full(&requests));

    // One that stops is started over
    let stopped = vec![schema(), group(vec![]), broken()];
    refresh(&s, stopped, true, ended + DAY).await;
    assert!(!status(&s, 43, 4).is_over);
    refresh(&s, all(), false, ended + DAY).await;
    assert!(status(&s, 43, 4).is_over);
}

#[tokio::test]
async fn the_tickets_that_continue_go_to_the_next_synced_sprint() {
    let s = synced(4);
    {
        let db = s.state.db().unwrap();
        plan(&db, &id_of(&db, 4));
        db.execute("UPDATE sprints SET sync_tickets = 1 WHERE id = 's44'", [])
            .unwrap();
    }
    set_days(&s, 43, &day(-9), &day(-1));
    set_days(&s, 44, &day(0), &day(9));
    let mut finished = raw(2, &[43, 44], &[]);
    finished["properties"]["Status"]["status"]["id"] = json!("released");
    let responses = vec![
        schema(),
        group(vec![raw(1, &[43, 44], &[]), finished]),
        ok(raw(3, &[], &[]).to_string()),
        ok(raw(4, &[], &[]).to_string()),
    ];
    let (outcome, _) = refresh(&s, responses, true, NOW).await;
    let left = Departures {
        deleted: 1,
        kept: 1,
    };
    assert_eq!(outcome, TicketsRefresh { left, ..read() });
    let db = s.state.db().unwrap();
    assert_eq!(place_of(&db, 1), Some((some("s44"), None)));
    drop(db);
    let continued = |n| status(&s, n, 0).continued;
    assert_eq!((continued(43), continued(44)), (1, 0));
    // Told once it ended only
    assert_eq!(status(&s, 43, -1).continued, 0);
}

#[tokio::test]
async fn a_ticket_that_notion_does_not_give_stays() {
    let s = synced(1);
    let responses = vec![schema(), group(vec![]), missing(), missing()];
    let (outcome, _) = refresh(&s, responses, true, NOW).await;
    assert_eq!(outcome, read());
    assert_eq!(status(&s, 43, 0).unavailable, 1);
    assert_eq!(
        place_of(&s.state.db().unwrap(), 1),
        Some((some("s43"), None))
    );
}

/// As `synced`, with only the tickets of the team 1, as a teammate picked it before `NOW`.
fn synced_with_team() -> Setup {
    let mut db = timeless(&[]);
    start_sprint(&mut db, 43, vec![], &[]);
    let choice = TeamChoice {
        teams: teams(Some(&[1]), false),
        people: Vec::new(),
    };
    sprint_teams::save(&db, "s43", Some(&choice), NOW).unwrap();
    connected_as_me(db)
}

#[tokio::test]
async fn new_teams_are_read_whole_with_the_tickets_of_the_user() {
    let s = synced_with_team();
    let pages = || {
        vec![
            raw_of(1, &[1], &[]),
            raw_of(2, &[2], &[]),
            raw_of(3, &[2], &[ME]),
        ]
    };
    // Even right after the last check
    let all = || vec![schema_with_teams(), group(pages())];
    let (outcome, requests) = refresh(&s, all(), false, NOW).await;
    assert_eq!(outcome, read());
    assert!(is_full(&requests));
    {
        let db = s.state.db().unwrap();
        assert_eq!(in_sprint(&db), [1, 3]);
        let choice = sprint_teams::load(&db, "s43").unwrap().unwrap();
        assert_eq!(choice.people.len(), 1);
    }
    assert_eq!(status(&s, 43, 0).teams, Some(teams(Some(&[1]), false)));

    // Then only what changed: a ticket gets the team, another one loses it
    let changed = vec![
        schema_with_teams(),
        group(vec![raw_of(2, &[1], &[]), raw_of(1, &[2], &[])]),
    ];
    let (_, requests) = refresh(&s, changed, false, NOW + 5 * MINUTE).await;
    assert!(!is_full(&requests));
    assert_eq!(in_sprint(&s.state.db().unwrap()), [2, 3]);

    // Once it's over, only if its teams change again
    set_days(&s, 43, &day(-3), &day(-1));
    refresh(&s, vec![], false, NOW + DAY).await;
    s.state
        .db()
        .unwrap()
        .execute("UPDATE sprints SET teams = NULL WHERE id = 's43'", [])
        .unwrap();
    let (_, requests) = refresh(&s, all(), false, NOW + DAY).await;
    assert!(is_full(&requests));
    assert_eq!(in_sprint(&s.state.db().unwrap()), [1, 2, 3]);
}

#[tokio::test]
async fn a_sprint_keeps_its_tickets_if_its_teams_cannot_be_read() {
    let s = synced_with_team();
    let all = vec![schema_with_teams(), group(vec![raw_of(1, &[1], &[])])];
    refresh(&s, all, false, NOW).await;
    let (outcome, _) = refresh(&s, vec![schema()], true, NOW + MINUTE).await;
    let obstacle = Obstacle::NoTeams {
        database: "Tickets".into(),
        column: "Teams".into(),
    };
    assert_eq!(outcome.obstacle, Some(obstacle));
    assert_eq!(in_sprint(&s.state.db().unwrap()), [1]);
}
