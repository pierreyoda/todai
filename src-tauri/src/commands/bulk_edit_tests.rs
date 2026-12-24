use serde_json::{json, Value};

use super::*;
use crate::{
    commands::{
        chantiers::tests::{setup as connected, Setup, NOW},
        ticket_sync::tests::{insert_regular, rows, start_with, status, ticket, two_chantiers},
    },
    notion::tickets::tests::{schema_json, ticket_id, ticket_json},
    testing::{ok, FakeServer, Request, Response},
};

fn option(id: &str) -> NotionOptionValue {
    NotionOptionValue {
        id: id.into(),
        name: id.into(),
        color: "blue".into(),
    }
}

fn edit(column: &str, options: &[&str]) -> BulkEdit {
    BulkEdit {
        column: NotionName {
            id: column.into(),
            name: column.into(),
        },
        options: options.iter().map(|id| option(id)).collect(),
    }
}

/// A workspace with the synced ticket 1, which is "doing", and whose status can become "released" or "todo".
fn synced() -> Setup {
    let mut db = two_chantiers();
    start_with(&mut db, 1, vec![ticket(1)]);
    save(&db, &edit("sT", &["todo", "released", "gone"])).unwrap();
    connected(db)
}

fn with_status(id: &str) -> Response {
    let mut page = ticket_json(1, &[]);
    page["properties"]["Status"] = status(id);
    ok(page.to_string())
}

fn schema() -> Response {
    ok(schema_json().to_string())
}

fn refusal(status: u16, code: &str) -> Response {
    let body = json!({ "object": "error", "status": status, "code": code, "message": "No." });
    (status, Vec::new(), body.to_string())
}

/// Sets the status of the ticket 1 from `expected` to `to`, as Notion gives `responses`, which must all be asked for.
async fn change(
    s: &Setup,
    (expected, to): (Option<&str>, &str),
    responses: Vec<Response>,
) -> (OptionOutcome, Vec<Request>) {
    let count = responses.len();
    let server = FakeServer::serve(responses);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let id = rows(&s.state.db().unwrap())[0].id.clone();
    let change = OptionChange {
        column_id: "sT",
        expected,
        option_id: to,
    };
    let now = Timestamp::from_second(NOW).unwrap();
    let outcome = set_option(&s.state, &notion, &s.secrets, &id, change, now)
        .await
        .unwrap();
    let requests = server.requests();
    assert_eq!(requests.len(), count);
    (outcome, requests)
}

/// Whether the ticket 1 is completed.
fn is_completed(s: &Setup) -> bool {
    rows(&s.state.db().unwrap())[0].completed_at.is_some()
}

/// The status that the link to the page of the ticket 1 shows.
fn shown_status(s: &Setup) -> String {
    let db = s.state.db().unwrap();
    let sql = "SELECT json_extract(snapshot, '$.data.status.name') FROM ticket_links WHERE kind = 'notion'";
    db.query_row(sql, [], |row| row.get(0)).unwrap()
}

fn methods(requests: &[Request]) -> Vec<&str> {
    requests.iter().map(|it| it.method.as_str()).collect()
}

#[test]
fn starts_with_the_column_of_the_tickets_and_no_option() {
    assert_eq!(load(&two_chantiers()).unwrap(), None);
    assert!(save(&two_chantiers(), &edit("sT", &[])).is_err());

    let mut db = two_chantiers();
    start_with(&mut db, 1, vec![ticket(1)]);
    let first = load(&db).unwrap().unwrap();
    assert_eq!((&*first.column.id, first.options.len()), ("sT", 0));

    for picked in [edit("pR", &["high"]), edit("sT", &["todo", "released"])] {
        save(&db, &picked).unwrap();
        assert_eq!(load(&db).unwrap(), Some(picked));
    }
}

#[tokio::test]
async fn sets_only_the_column_then_updates_the_ticket() {
    let s = synced();
    let responses = vec![with_status("doing"), schema(), with_status("released")];
    let (outcome, requests) = change(&s, (Some("doing"), "released"), responses).await;
    assert_eq!(outcome, OptionOutcome::Updated);
    assert_eq!(methods(&requests), ["GET", "GET", "PATCH"]);
    assert_eq!(
        requests[2].path,
        format!("/pages/{}", ticket_id(1).as_str())
    );
    let body: Value = serde_json::from_str(&requests[2].body).unwrap();
    assert_eq!(
        body,
        json!({ "properties": { "sT": { "status": { "id": "released" } } } })
    );
    assert!(is_completed(&s));
    assert_eq!(shown_status(&s), "released");
}

#[tokio::test]
async fn a_select_column_is_set_as_such() {
    let s = synced();
    save(&s.state.db().unwrap(), &edit("pR", &["high"])).unwrap();
    let priority = |id: &str| json!({ "id": "pR", "type": "select", "select": { "id": id, "name": id, "color": "red" } });
    let page = |id: &str| {
        let mut page = ticket_json(1, &[]);
        page["properties"]["Priority"] = priority(id);
        ok(page.to_string())
    };
    let mut schema = schema_json();
    schema["properties"]["Priority"] = json!({ "id": "pR", "type": "select", "select": { "options": [
        { "id": "low", "name": "Low", "color": "gray" }, { "id": "high", "name": "High", "color": "red" },
    ] } });
    let server = FakeServer::serve(vec![page("low"), ok(schema.to_string()), page("high")]);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let id = rows(&s.state.db().unwrap())[0].id.clone();
    let change = OptionChange {
        column_id: "pR",
        expected: Some("low"),
        option_id: "high",
    };
    let now = Timestamp::from_second(NOW).unwrap();
    let outcome = set_option(&s.state, &notion, &s.secrets, &id, change, now).await;
    assert_eq!(outcome.unwrap(), OptionOutcome::Updated);
    let body: Value = serde_json::from_str(&server.requests()[2].body).unwrap();
    assert_eq!(
        body,
        json!({ "properties": { "pR": { "select": { "id": "high" } } } })
    );
    assert!(!is_completed(&s));
}

#[tokio::test]
async fn leaves_a_page_that_changed_since() {
    let s = synced();
    let responses = vec![with_status("released"), schema()];
    let (outcome, requests) = change(&s, (Some("doing"), "todo"), responses).await;
    assert_eq!(
        outcome,
        OptionOutcome::Changed {
            current: Some(option("released"))
        }
    );
    assert_eq!(methods(&requests), ["GET", "GET"]);
    // What was read is kept
    assert!(is_completed(&s));

    let (outcome, _) = change(&s, (None, "todo"), vec![with_status("doing"), schema()]).await;
    assert!(matches!(outcome, OptionOutcome::Changed { .. }));
}

#[tokio::test]
async fn does_not_write_an_option_that_the_page_already_has() {
    let s = synced();
    // As when trying again a change whose answer was lost
    let responses = vec![with_status("released"), schema()];
    let (outcome, requests) = change(&s, (Some("doing"), "released"), responses).await;
    assert_eq!(outcome, OptionOutcome::Unchanged);
    assert_eq!(methods(&requests), ["GET", "GET"]);
    assert!(is_completed(&s));
}

#[tokio::test]
async fn never_asks_for_an_option_that_notion_does_not_have() {
    let s = synced();
    let responses = vec![with_status("doing"), schema(), schema()];
    let (outcome, requests) = change(&s, (Some("doing"), "gone"), responses).await;
    assert_eq!(outcome, OptionOutcome::Missing);
    assert_eq!(methods(&requests), ["GET", "GET", "GET"]);
}

#[tokio::test]
async fn refuses_what_the_user_did_not_pick() {
    let s = synced();
    insert_regular(&s.state.db().unwrap(), "regular", 2);
    let server = FakeServer::serve(Vec::new());
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let now = Timestamp::from_second(NOW).unwrap();
    let synced = rows(&s.state.db().unwrap())
        .into_iter()
        .find(|row| row.page.is_some())
        .unwrap()
        .id;
    for (ticket_id, column_id, option_id) in [
        (&*synced, "sT", "dropped"),
        (&*synced, "pE", "released"),
        ("regular", "sT", "released"),
        ("unknown", "sT", "released"),
    ] {
        let change = OptionChange {
            column_id,
            expected: Some("doing"),
            option_id,
        };
        let refused = set_option(&s.state, &notion, &s.secrets, ticket_id, change, now).await;
        assert!(refused.is_err(), "{ticket_id} {column_id} {option_id}");
    }
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn tells_a_token_that_cannot_change_pages_from_a_page_out_of_reach() {
    let s = synced();
    let doing = || with_status("doing");
    let cannot_write = vec![doing(), schema(), refusal(403, "restricted_resource")];
    let (outcome, _) = change(&s, (Some("doing"), "released"), cannot_write).await;
    assert_eq!(outcome, OptionOutcome::NotAllowed);

    let missing = || refusal(404, "object_not_found");
    let responses = vec![missing(), missing()];
    let (outcome, _) = change(&s, (Some("doing"), "released"), responses).await;
    assert_eq!(outcome, OptionOutcome::Gone);

    let mut trashed = ticket_json(1, &[]);
    trashed["in_trash"] = json!(true);
    let responses = vec![ok(trashed.to_string()), schema()];
    let (outcome, _) = change(&s, (Some("doing"), "released"), responses).await;
    assert_eq!(outcome, OptionOutcome::Gone);
    assert!(!is_completed(&s));
}

#[tokio::test]
async fn a_lost_answer_leaves_a_doubt_but_not_a_failed_read() {
    let s = synced();
    let offline = |is_unsure| OptionOutcome::Problem {
        problem: IntegrationProblem::Offline,
        is_unsure,
    };
    let broken = || refusal(503, "service_unavailable");
    let (outcome, _) = change(&s, (Some("doing"), "released"), vec![broken()]).await;
    assert_eq!(outcome, offline(false));

    let responses = vec![with_status("doing"), schema(), broken()];
    let (outcome, _) = change(&s, (Some("doing"), "released"), responses).await;
    assert_eq!(outcome, offline(true));

    let responses = vec![
        with_status("doing"),
        schema(),
        refusal(400, "validation_error"),
    ];
    let (outcome, _) = change(&s, (Some("doing"), "released"), responses).await;
    assert!(matches!(
        outcome,
        OptionOutcome::Problem {
            problem: IntegrationProblem::Failed { .. },
            is_unsure: false
        }
    ));
    assert!(!is_completed(&s));
}

#[tokio::test]
async fn reads_the_page_again_when_notion_only_answers_its_id() {
    let s = synced();
    let id = json!({ "object": "page", "id": ticket_id(1).as_str() });
    let responses = vec![
        with_status("doing"),
        schema(),
        ok(id.to_string()),
        with_status("released"),
    ];
    let (outcome, _) = change(&s, (Some("doing"), "released"), responses).await;
    assert_eq!(outcome, OptionOutcome::Updated);
    assert!(is_completed(&s));
}
