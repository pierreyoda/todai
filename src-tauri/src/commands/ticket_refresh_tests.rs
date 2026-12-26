use serde_json::{json, Value};

use super::*;
use crate::{
    commands::{
        chantiers::tests::{group, setup as connected, Setup, NOW},
        ticket_statuses::tests::shown,
        ticket_sync::{
            self,
            tests::{
                chantier, in_chantiers, insert_regular, page_url, plan, rows, start_with, ticket,
                two_chantiers,
            },
        },
    },
    notion::{
        sprints::tests::{setup as sprints_setup, sprint_id},
        tickets::tests::{
            in_sprints, pull_json, pull_url, schema_json, setup as tickets_setup, ticket_id,
            ticket_json, with_sprints,
        },
    },
    testing::{ok, FakeServer, Request, Response},
};

pub(in crate::commands) const MINUTE: i64 = 60;
pub(in crate::commands) const DAY: i64 = 24 * 60 * MINUTE;

pub(in crate::commands) fn at(seconds: i64) -> Timestamp {
    Timestamp::from_second(seconds).unwrap()
}

fn schema() -> Response {
    ok(schema_json().to_string())
}

pub(in crate::commands) fn missing() -> Response {
    (404, Vec::new(), r#"{"code":"object_not_found"}"#.into())
}

pub(in crate::commands) fn broken() -> Response {
    (500, Vec::new(), "{}".into())
}

/// The page of the ticket `n`, once `change` changed its columns.
fn page(n: u32, change: impl FnOnce(&mut Value)) -> Value {
    let mut page = ticket_json(n, &[]);
    change(&mut page["properties"]);
    page
}

fn unchanged(n: u32) -> Value {
    page(n, |_| {})
}

/// A workspace where the tickets 1 to `count` of the chantier `c1` were synced a minute before `NOW`.
fn synced(count: u32) -> Setup {
    let mut db = two_chantiers();
    start_with(&mut db, 1, (1..=count).map(ticket).collect());
    connected(db)
}

/// Refreshes the tickets of `c1` at `now`, as `refresh_scope`.
async fn refresh_with(
    s: &Setup,
    responses: Vec<Response>,
    force: bool,
    now: i64,
) -> (TicketsRefresh, Vec<Request>) {
    refresh_scope(s, &chantier("c1"), responses, force, now).await
}

/// Refreshes the tickets of `scope` at `now`, as Notion gives `responses`, which must all be asked for.
pub(in crate::commands) async fn refresh_scope(
    s: &Setup,
    scope: &SyncScope,
    responses: Vec<Response>,
    force: bool,
    now: i64,
) -> (TicketsRefresh, Vec<Request>) {
    let expected = responses.len();
    let server = FakeServer::serve(responses);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let outcome = refresh(&s.state, &notion, &s.secrets, scope, force, at(now))
        .await
        .unwrap();
    let requests = server.requests();
    assert_eq!(requests.len(), expected);
    (outcome, requests)
}

pub(in crate::commands) fn read() -> TicketsRefresh {
    TicketsRefresh {
        is_read: true,
        ..TicketsRefresh::default()
    }
}

fn sync_of(s: &Setup, chantier_id: &str) -> TicketSyncStatus {
    ticket_sync(
        &s.state.db().unwrap(),
        &chantier(chantier_id),
        &today().unwrap(),
    )
    .unwrap()
}

/// When the links to the pages were last fetched.
pub(in crate::commands) fn fetched(s: &Setup) -> Vec<Option<i64>> {
    let db = s.state.db().unwrap();
    let mut statement = db
        .prepare(
            "SELECT fetched_at FROM ticket_links WHERE kind = 'notion' ORDER BY created_at, id",
        )
        .unwrap();
    let rows = statement.query_map([], |row| row.get(0)).unwrap();
    rows.map(|row| row.unwrap()).collect()
}

#[tokio::test]
async fn reads_what_changed_then_everything_each_day() {
    let s = synced(2);
    let (outcome, _) = refresh_with(&s, vec![], false, NOW).await;
    assert_eq!(outcome, TicketsRefresh::default());

    let renamed = page(1, |page| {
        page["Name"]["title"] = json!([{ "plain_text": "Renamed" }]);
    });
    let changed = vec![schema(), group(vec![renamed])];
    let (outcome, requests) = refresh_with(&s, changed, false, NOW + 5 * MINUTE).await;
    assert_eq!(outcome, read());
    let query: Value = serde_json::from_str(&requests[1].body).unwrap();
    // A minute earlier than the last time, as Notion rounds it
    let since = at(NOW - 2 * MINUTE).to_string();
    assert_eq!(
        query["filter"]["and"][1]["last_edited_time"]["on_or_after"],
        since
    );
    assert_eq!(rows(&s.state.db().unwrap())[0].title, "Renamed");
    // Those that didn't change aren't to be asked for one by one either
    assert_eq!(fetched(&s), [Some(NOW + 5 * MINUTE); 2]);
    assert_eq!(sync_of(&s, "c1").checked_at, Some(at(NOW + 5 * MINUTE)));

    let all = || vec![schema(), group(vec![unchanged(1), unchanged(2)])];
    for (force, now) in [(true, NOW + 6 * MINUTE), (false, NOW + 6 * MINUTE + DAY)] {
        let (_, requests) = refresh_with(&s, all(), force, now).await;
        let query: Value = serde_json::from_str(&requests[1].body).unwrap();
        assert_eq!(query["filter"]["property"], "rL%3Dt");
    }
}

#[tokio::test]
async fn another_setup_reads_everything() {
    let s = synced(1);
    let mut other = tickets_setup();
    other.people_column = None;
    setup::save_tickets(&s.state.db().unwrap(), Some(&other), NOW).unwrap();
    let all = vec![schema(), group(vec![unchanged(1)])];
    let (outcome, requests) = refresh_with(&s, all, false, NOW).await;
    assert_eq!(outcome, read());
    assert!(!requests[1].body.contains("last_edited_time\":{"));
}

#[tokio::test]
async fn a_new_page_gets_a_ticket_with_its_pull_requests() {
    let s = synced(1);
    let responses = vec![
        schema(),
        group(vec![ticket_json(2, &[7])]),
        group(vec![pull_json(7, &[2])]),
    ];
    refresh_with(&s, responses, false, NOW + 5 * MINUTE).await;
    let tickets = rows(&s.state.db().unwrap());
    assert_eq!(tickets[1].links, [page_url(2), pull_url(7)]);

    // Known since: not asked for again
    let again = vec![schema(), group(vec![ticket_json(2, &[7])])];
    refresh_with(&s, again, false, NOW + 10 * MINUTE).await;
    let gone = vec![schema(), group(vec![ticket_json(2, &[])])];
    refresh_with(&s, gone, false, NOW + 15 * MINUTE).await;
    let tickets = rows(&s.state.db().unwrap());
    assert_eq!(tickets[1].links, [page_url(2)]);
}

#[tokio::test]
async fn asks_for_each_page_that_a_full_check_does_not_give() {
    let s = synced(7);
    {
        let db = s.state.db().unwrap();
        let ids: Vec<String> = rows(&db).into_iter().map(|row| row.id).collect();
        plan(&db, &ids[2]);
        db.execute("UPDATE chantiers SET sync_tickets = 1 WHERE id = 'c2'", [])
            .unwrap();
    }
    // Its weight changed too: it isn't an estimate of the user then
    let to = |n: u32, chantiers: &[u32]| {
        let page = page(n, |page| {
            page["Chantiers"] = in_chantiers(chantiers);
            page["Points"]["number"] = json!(8);
        });
        ok(page.to_string())
    };
    let mut in_trash = unchanged(5);
    in_trash["in_trash"] = json!(true);
    let mut elsewhere = unchanged(7);
    elsewhere["parent"] = json!({ "type": "page_id", "page_id": ticket_id(1).as_str() });
    elsewhere["properties"] = json!({ "title": elsewhere["properties"]["Name"] });
    let responses = vec![
        schema(),
        group(vec![unchanged(1)]),
        to(2, &[]),
        to(3, &[]),
        to(4, &[2]),
        ok(in_trash.to_string()),
        missing(),
        missing(),
        ok(elsewhere.to_string()),
    ];
    let (outcome, _) = refresh_with(&s, responses, true, NOW).await;
    let left = Departures {
        deleted: 3,
        kept: 1,
    };
    assert_eq!(outcome, TicketsRefresh { left, ..read() });
    let tickets = rows(&s.state.db().unwrap());
    let deleted: Vec<bool> = tickets.iter().map(|row| row.deleted).collect();
    assert_eq!(deleted, [false, true, false, false, true, false, true]);
    assert_eq!((&tickets[2].page, &tickets[2].chantier_id), (&None, &None));
    assert_eq!(tickets[3].chantier_id.as_deref(), Some("c2"));
    assert_eq!(tickets[5].chantier_id.as_deref(), Some("c1"));
    assert_eq!(sync_of(&s, "c1").unavailable, 1);
}

#[tokio::test]
async fn an_incomplete_check_removes_nothing() {
    let s = synced(3);
    // One that can't be read
    let responses = vec![
        schema(),
        group(vec![unchanged(1), json!({ "object": "page" })]),
    ];
    let (outcome, _) = refresh_with(&s, responses, true, NOW).await;
    assert_eq!(outcome, read());

    // Notion stops after the first group: what it gave is kept, and everything is read again the next time
    let renamed = page(1, |page| {
        page["Name"]["title"] = json!([{ "plain_text": "Renamed" }]);
    });
    let first = json!({ "results": [renamed], "has_more": true, "next_cursor": "c" });
    let responses = vec![schema(), ok(first.to_string()), broken()];
    let (outcome, _) = refresh_with(&s, responses, true, NOW).await;
    assert!(outcome.is_read && outcome.problem.is_some());
    let tickets = rows(&s.state.db().unwrap());
    assert_eq!(tickets[0].title, "Renamed");
    assert!(tickets.iter().all(|row| !row.deleted));
    let all = vec![schema(), group((1..=3).map(unchanged).collect())];
    let (_, requests) = refresh_with(&s, all, false, NOW + MINUTE).await;
    assert!(!requests[1].body.contains("on_or_after"));
}

#[tokio::test]
async fn a_problem_or_an_obstacle_changes_nothing() {
    let s = synced(1);
    let before = rows(&s.state.db().unwrap());
    let (outcome, _) = refresh_with(&s, vec![broken()], true, NOW).await;
    assert!(!outcome.is_read && outcome.problem.is_some());
    let (outcome, _) = refresh_with(&s, vec![missing()], true, NOW).await;
    let database = "Tickets".to_string();
    assert_eq!(
        outcome.obstacle,
        Some(Obstacle::NoAccess {
            database: database.clone()
        })
    );
    let mut without_status = schema_json();
    let columns = without_status["properties"].as_object_mut().unwrap();
    columns.remove("Status");
    let (outcome, _) = refresh_with(&s, vec![ok(without_status.to_string())], true, NOW).await;
    let columns = vec!["Status".to_string()];
    assert_eq!(
        outcome.obstacle,
        Some(Obstacle::MissingColumns { database, columns })
    );
    assert_eq!(rows(&s.state.db().unwrap()), before);
    assert_eq!(sync_of(&s, "c1").checked_at, Some(at(NOW - MINUTE)));
}

#[tokio::test]
async fn does_nothing_unless_synced_and_connected() {
    let s = connected(two_chantiers());
    let (outcome, _) = refresh_with(&s, vec![], true, NOW).await;
    assert_eq!(outcome, TicketsRefresh::default());
    assert_eq!(sync_of(&s, "c1"), TicketSyncStatus::default());

    let s = synced(1);
    crate::workspaces::set_notion_account(&s.state.app_db(), &s.workspace_id, None).unwrap();
    let (outcome, _) = refresh_with(&s, vec![], true, NOW).await;
    assert_eq!(outcome, TicketsRefresh::default());
}

#[tokio::test]
async fn drops_what_was_read_once_the_synchronization_or_its_setup_changed() {
    type Change = fn(&Setup);
    let changes: [Change; 3] = [
        |s| {
            crate::workspaces::set_notion_account(&s.state.app_db(), &s.workspace_id, None)
                .unwrap();
        },
        |s| {
            let mut other = tickets_setup();
            other.weight_column = None;
            setup::save_tickets(&s.state.db().unwrap(), Some(&other), NOW).unwrap();
        },
        |s| {
            let db = s.state.db().unwrap();
            db.execute("UPDATE chantiers SET sync_tickets = 0", [])
                .unwrap();
        },
    ];
    for change in changes {
        let s = std::sync::Arc::new(synced(1));
        let before = rows(&s.state.db().unwrap());
        let changed = s.clone();
        let renamed = page(1, |page| {
            page["Name"]["title"] = json!([{ "plain_text": "Renamed" }]);
        });
        let mut responses = vec![schema(), group(vec![renamed])].into_iter();
        let server = FakeServer::answering(2, move |_| {
            let response = responses.next().unwrap();
            if responses.len() == 0 {
                change(&changed);
            }
            response
        });
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let scope = chantier("c1");
        let outcome = refresh(&s.state, &notion, &s.secrets, &scope, true, at(NOW));
        assert_eq!(outcome.await.unwrap(), TicketsRefresh::default());
        assert_eq!(rows(&s.state.db().unwrap()), before);
    }
}

#[tokio::test]
async fn tells_what_is_deleted_or_in_another_chantier() {
    let mut db = two_chantiers();
    let both = crate::notion::tickets::tests::fetched(page(1, |page| {
        page["Chantiers"] = in_chantiers(&[1, 2]);
    }));
    start_with(&mut db, 1, vec![both.clone(), ticket(2)]);
    start_with(&mut db, 2, vec![both]);
    db.execute(
        "UPDATE tickets SET deleted_at = 1 WHERE title = 'Ticket 2'",
        [],
    )
    .unwrap();
    let s = connected(db);
    let first = sync_of(&s, "c1");
    assert!(first.is_on && first.elsewhere.is_empty());
    assert_eq!(first.deleted, 1);
    let expected = Elsewhere {
        chantier_id: "c1".into(),
        name: "c1".into(),
        count: 1,
    };
    assert_eq!(sync_of(&s, "c2").elsewhere, [expected]);
}

#[tokio::test]
async fn a_synced_ticket_refuses_what_notion_decides() {
    let s = synced(2);
    let mut db = s.state.db().unwrap();
    insert_regular(&db, "mine", 3);
    let id = rows(&db)
        .into_iter()
        .find(|row| row.title == "Ticket 1")
        .unwrap()
        .id;
    let links = |db: &Connection| -> Vec<String> {
        let mut statement = db
            .prepare("SELECT id FROM ticket_links WHERE ticket_id = ?1")
            .unwrap();
        let ids = statement.query_map([&id], |row| row.get(0)).unwrap();
        ids.map(|id| id.unwrap()).collect()
    };
    let before = rows(&db);
    for link in links(&db) {
        assert!(crate::commands::links::delete_link(&mut db, &link, NOW).is_err());
    }
    assert_eq!(rows(&db), before);
    crate::commands::links::delete_link(&mut db, "link-mine", NOW).unwrap();

    let stopped = crate::commands::synced_tickets::stop(&db, &[chantier("c1")], NOW).unwrap();
    assert_eq!(stopped.departures.deleted, 2);
    drop(db);
    // Nothing to check anymore
    assert_eq!(sync_of(&s, "c1"), TicketSyncStatus::default());
    assert!(ticket_sync::scope_page(&s.state.db().unwrap(), &chantier("c1")).is_ok());
}

#[tokio::test]
async fn the_tickets_keep_telling_the_sprints_that_they_are_in() {
    let s = synced(1);
    setup::save_sprints(&s.state.db().unwrap(), Some(&sprints_setup()), NOW).unwrap();
    let responses = vec![
        ok(with_sprints(schema_json()).to_string()),
        group(vec![in_sprints(ticket_json(1, &[]), &[43])]),
    ];
    let (_, requests) = refresh_with(&s, responses, true, NOW).await;
    assert!(requests[1].path.contains("filter_properties=sP%3Fr"));
    let snapshot: String = s
        .state
        .db()
        .unwrap()
        .query_row("SELECT snapshot FROM ticket_links", [], |row| row.get(0))
        .unwrap();
    assert!(snapshot.contains(sprint_id(43).as_str()));
}

#[tokio::test]
async fn keeps_the_statuses_and_reads_everything_once_one_is_renamed() {
    let s = synced(1);
    let statuses = || shown(&s.state.db().unwrap());
    let quick = |schema: Value| vec![ok(schema.to_string()), group(vec![])];
    refresh_with(&s, quick(schema_json()), false, NOW + 5 * MINUTE).await;
    assert_eq!(statuses(), ["todo", "doing", "released", "dropped"]);

    let mut renamed = schema_json();
    renamed["properties"]["Status"]["status"]["options"][0]["name"] = json!("Next");
    let known = vec![ok(renamed.to_string()), group(vec![])];
    refresh_with(&s, known, false, NOW + 10 * MINUTE).await;
    let all = vec![ok(renamed.to_string()), group(vec![unchanged(1)])];
    let (_, requests) = refresh_with(&s, all, false, NOW + 15 * MINUTE).await;
    let query: Value = serde_json::from_str(&requests[1].body).unwrap();
    assert_eq!(query["filter"]["property"], "rL%3Dt");
}
