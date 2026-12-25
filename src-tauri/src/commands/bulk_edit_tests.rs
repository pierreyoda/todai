use serde_json::{json, Value};

use super::*;
use crate::{
    commands::{
        chantiers::tests::{setup as connected, Setup, NOW},
        sprint_change::tests::AT,
        ticket_places::{
            self,
            tests::{id_of, place_of, some, workspace},
        },
        ticket_sync::sprint_tests::{raw, schema as sprints_schema, start_sprint},
        ticket_sync::tests::{
            apply_at, insert_regular, rows, start_with, status, ticket, two_chantiers,
        },
    },
    notion::{
        sprints::tests::sprint_id,
        tickets::tests::{schema_json, ticket_id, ticket_json, with_sprints},
    },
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

fn setting(column_id: &str, expected: Option<&str>, option_id: &str) -> TicketEdit {
    TicketEdit {
        option: Some(OptionEdit {
            column_id: column_id.into(),
            expected: expected.map(String::from),
            option_id: option_id.into(),
        }),
        sprint: None,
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
) -> (ChangeOutcome, Vec<Request>) {
    let count = responses.len();
    let server = FakeServer::serve(responses);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let id = rows(&s.state.db().unwrap())[0].id.clone();
    let edit = setting("sT", expected, to);
    let now = Timestamp::from_second(NOW).unwrap();
    let outcome = super::change(&s.state, &notion, &s.secrets, &id, &edit, now)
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
    assert_eq!(outcome, ChangeOutcome::Updated);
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
    let edit = setting("pR", Some("low"), "high");
    let now = Timestamp::from_second(NOW).unwrap();
    let outcome = super::change(&s.state, &notion, &s.secrets, &id, &edit, now).await;
    assert_eq!(outcome.unwrap(), ChangeOutcome::Updated);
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
        ChangeOutcome::Changed {
            current: Some(option("released"))
        }
    );
    assert_eq!(methods(&requests), ["GET", "GET"]);
    // What was read is kept
    assert!(is_completed(&s));

    let (outcome, _) = change(&s, (None, "todo"), vec![with_status("doing"), schema()]).await;
    assert!(matches!(outcome, ChangeOutcome::Changed { .. }));
}

#[tokio::test]
async fn does_not_write_an_option_that_the_page_already_has() {
    let s = synced();
    // As when trying again a change whose answer was lost
    let responses = vec![with_status("released"), schema()];
    let (outcome, requests) = change(&s, (Some("doing"), "released"), responses).await;
    assert_eq!(outcome, ChangeOutcome::Unchanged);
    assert_eq!(methods(&requests), ["GET", "GET"]);
    assert!(is_completed(&s));
}

#[tokio::test]
async fn never_asks_for_an_option_that_notion_does_not_have() {
    let s = synced();
    let responses = vec![with_status("doing"), schema(), schema()];
    let (outcome, requests) = change(&s, (Some("doing"), "gone"), responses).await;
    assert_eq!(outcome, ChangeOutcome::Missing);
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
        let edit = setting(column_id, Some("doing"), option_id);
        let refused = super::change(&s.state, &notion, &s.secrets, ticket_id, &edit, now).await;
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
    assert_eq!(outcome, ChangeOutcome::NotAllowed);

    let missing = || refusal(404, "object_not_found");
    let responses = vec![missing(), missing()];
    let (outcome, _) = change(&s, (Some("doing"), "released"), responses).await;
    assert_eq!(outcome, ChangeOutcome::Gone);

    let mut trashed = ticket_json(1, &[]);
    trashed["in_trash"] = json!(true);
    let responses = vec![ok(trashed.to_string()), schema()];
    let (outcome, _) = change(&s, (Some("doing"), "released"), responses).await;
    assert_eq!(outcome, ChangeOutcome::Gone);
    assert!(!is_completed(&s));
}

#[tokio::test]
async fn a_lost_answer_leaves_a_doubt_but_not_a_failed_read() {
    let s = synced();
    let offline = |is_unsure| ChangeOutcome::Problem {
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
        ChangeOutcome::Problem {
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
    assert_eq!(outcome, ChangeOutcome::Updated);
    assert!(is_completed(&s));
}

/// A workspace whose synced sprint 43 has the ticket 1, also in the ended sprint 42, in a chantier that isn't synced.
fn in_sprint(synced: &[u32]) -> Setup {
    let mut db = workspace(synced);
    start_sprint(
        &mut db,
        43,
        vec![ticket_places::tests::ticket(1, &[42, 43], &[1])],
        &[],
    );
    save(&db, &edit("sT", &["released"])).unwrap();
    connected(db)
}

fn moving(expected: &[&str], to: Option<&str>) -> TicketEdit {
    TicketEdit {
        option: None,
        sprint: Some(SprintEdit {
            expected: expected.iter().map(|id| id.to_string()).collect(),
            sprint_id: to.map(String::from),
            is_single: false,
        }),
    }
}

async fn change_with(
    s: &Setup,
    edit: &TicketEdit,
    responses: Vec<Response>,
) -> (Result<ChangeOutcome>, Vec<Request>) {
    let count = responses.len();
    let server = FakeServer::serve(responses);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let id = id_of(&s.state.db().unwrap(), 1);
    let now = Timestamp::from_second(AT).unwrap();
    let outcome = super::change(&s.state, &notion, &s.secrets, &id, edit, now).await;
    let requests = server.requests();
    assert_eq!(requests.len(), count);
    (outcome, requests)
}

fn page_in(sprints: &[u32]) -> Response {
    ok(raw(1, sprints, &[1]).to_string())
}

fn written(request: &Request) -> Value {
    let body: Value = serde_json::from_str(&request.body).unwrap();
    body["properties"].clone()
}

fn sprint(s: &Setup) -> Option<String> {
    place_of(&s.state.db().unwrap(), 1).unwrap().0
}

/// Gives the ticket 1 what its page tells, as a refresh.
fn refresh(s: &Setup, sprints: &[u32]) {
    let ticket = ticket_places::tests::ticket(1, sprints, &[1]);
    apply_at(&s.state.db().unwrap(), &[ticket], AT);
}

#[tokio::test]
async fn puts_a_ticket_in_a_sprint_where_the_refreshes_keep_it() {
    // Whether the tickets of the new sprint are synced or not. The ended one keeps the ticket in todai.
    for synced in [&[42, 43, 44][..], &[42, 43]] {
        let s = in_sprint(synced);
        assert_eq!(sprint(&s), some("s43"));
        let responses = vec![page_in(&[42, 43]), sprints_schema(), page_in(&[42, 44])];
        let (outcome, requests) = change_with(&s, &moving(&["s43"], Some("s44")), responses).await;
        assert_eq!(outcome.unwrap(), ChangeOutcome::Updated);
        assert_eq!(methods(&requests), ["GET", "GET", "PATCH"]);
        let ids = [42, 44].map(|n| json!({ "id": sprint_id(n).as_str() }));
        assert_eq!(
            written(&requests[2]),
            json!({ "sP%3Fr": { "relation": ids } })
        );
        assert_eq!(sprint(&s), some("s44"));
        refresh(&s, &[42, 44]);
        assert_eq!(sprint(&s), some("s44"), "{synced:?}");
    }

    let s = in_sprint(&[42, 43]);
    let responses = vec![page_in(&[42, 43]), sprints_schema(), page_in(&[42])];
    let (outcome, _) = change_with(&s, &moving(&["s43"], None), responses).await;
    assert_eq!(outcome.unwrap(), ChangeOutcome::Updated);
    assert_eq!(sprint(&s), None);
    refresh(&s, &[42]);
    assert_eq!(sprint(&s), None);
}

#[tokio::test]
async fn puts_a_ticket_back_in_the_previous_sprint() {
    let ids = |sprints: &[u32]| {
        let pages = sprints
            .iter()
            .map(|n| json!({ "id": sprint_id(*n).as_str() }));
        json!({ "sP%3Fr": { "relation": pages.collect::<Vec<_>>() } })
    };
    for (before, expected, after) in [
        (&[43][..], &["s43"][..], &[42][..]),
        (&[42, 43], &["s42", "s43"], &[42]),
        // An older one stays
        (&[41, 43, 44], &["s43", "s44"], &[41, 42]),
    ] {
        let s = in_sprint(&[42, 43]);
        let responses = vec![page_in(before), sprints_schema(), page_in(after)];
        let (outcome, requests) = change_with(&s, &moving(expected, Some("s42")), responses).await;
        assert_eq!(outcome.unwrap(), ChangeOutcome::Updated);
        assert_eq!(written(&requests[2]), ids(after));
        assert_eq!(sprint(&s), some("s42"));
        refresh(&s, after);
        assert_eq!(sprint(&s), some("s42"), "{before:?}");
    }

    // Already there, then moved meanwhile
    let s = in_sprint(&[42, 43]);
    let back = moving(&["s42", "s43"], Some("s42"));
    let (outcome, _) = change_with(&s, &back, vec![page_in(&[42]), sprints_schema()]).await;
    assert_eq!(outcome.unwrap(), ChangeOutcome::Unchanged);
    let (outcome, _) = change_with(&s, &back, vec![page_in(&[44]), sprints_schema()]).await;
    let sprints = vec!["Sprint 44".to_string()];
    assert_eq!(outcome.unwrap(), ChangeOutcome::Moved { sprints });
}

#[tokio::test]
async fn a_ticket_of_a_synced_chantier_stays_in_a_previous_sprint_that_is_not_synced() {
    let s = in_sprint(&[43]);
    ticket_places::tests::set_synced(&s.state.db().unwrap(), "chantiers", "c1", true);
    let responses = vec![page_in(&[43]), sprints_schema(), page_in(&[42])];
    let (outcome, _) = change_with(&s, &moving(&["s43"], Some("s42")), responses).await;
    assert_eq!(outcome.unwrap(), ChangeOutcome::Updated);
    assert_eq!(sprint(&s), some("s42"));
    refresh(&s, &[42]);
    assert_eq!(sprint(&s), some("s42"));
}

#[tokio::test]
async fn a_ticket_that_nothing_keeps_leaves() {
    let s = in_sprint(&[43]);
    let responses = vec![page_in(&[42, 43]), sprints_schema(), page_in(&[42, 44])];
    let (outcome, _) = change_with(&s, &moving(&["s43"], Some("s44")), responses).await;
    assert_eq!(outcome.unwrap(), ChangeOutcome::Updated);
    assert_eq!(place_of(&s.state.db().unwrap(), 1), None);
}

#[tokio::test]
async fn sets_the_status_and_the_sprint_at_once_or_only_the_one_that_is_missing() {
    let both = || TicketEdit {
        option: setting("sT", Some("doing"), "released").option,
        ..moving(&["s43"], Some("s44"))
    };
    let page = |id: &str, sprints: &[u32]| {
        let mut page = raw(1, sprints, &[1]);
        page["properties"]["Status"] = status(id);
        ok(page.to_string())
    };
    let done = || page("released", &[42, 44]);
    let released = json!({ "status": { "id": "released" } });
    let ids = [42, 44].map(|n| json!({ "id": sprint_id(n).as_str() }));
    let moved = json!({ "relation": ids });

    for (read, expected) in [
        (
            page("doing", &[42, 43]),
            json!({ "sT": released, "sP%3Fr": moved }),
        ),
        (page("released", &[42, 43]), json!({ "sP%3Fr": moved })),
        (page("doing", &[42, 44]), json!({ "sT": released })),
    ] {
        let s = in_sprint(&[42, 43]);
        let (outcome, requests) =
            change_with(&s, &both(), vec![read, sprints_schema(), done()]).await;
        assert_eq!(outcome.unwrap(), ChangeOutcome::Updated);
        assert_eq!(written(&requests[2]), expected);
        assert_eq!((is_completed(&s), sprint(&s)), (true, some("s44")));
    }

    // Neither is written once one of them changed
    let s = in_sprint(&[42, 43]);
    let responses = vec![page("doing", &[42, 45]), sprints_schema()];
    let (outcome, _) = change_with(&s, &both(), responses).await;
    let sprints = vec!["Sprint 45".to_string()];
    assert_eq!(outcome.unwrap(), ChangeOutcome::Moved { sprints });
    let responses = vec![page("todo", &[42, 43]), sprints_schema()];
    let (outcome, _) = change_with(&s, &both(), responses).await;
    assert!(matches!(outcome.unwrap(), ChangeOutcome::Changed { .. }));

    let s = in_sprint(&[42, 43]);
    let (outcome, _) = change_with(&s, &both(), vec![done(), sprints_schema()]).await;
    assert_eq!(outcome.unwrap(), ChangeOutcome::Unchanged);
    assert_eq!(sprint(&s), some("s44"));
}

#[tokio::test]
async fn never_writes_sprints_that_it_cannot_tell() {
    let s = in_sprint(&[42, 43]);
    let to_next = moving(&["s43"], Some("s44"));
    let mut cut = raw(1, &[42, 43], &[1]);
    cut["properties"]["Sprint"]["has_more"] = json!(true);
    let responses = vec![ok(cut.to_string()), sprints_schema()];
    let (outcome, _) = change_with(&s, &to_next, responses).await;
    assert_eq!(outcome.unwrap(), ChangeOutcome::TooManySprints);

    let without = vec![with_status("doing"), schema()];
    let (outcome, _) = change_with(&s, &to_next, without).await;
    assert_eq!(outcome.unwrap(), ChangeOutcome::Missing);

    // The user didn't confirm that it replaces the ended one
    let mut single = with_sprints(schema_json());
    single["properties"]["Sprint"]["relation"]["limit"] = json!(1);
    let single = || ok(single.to_string());
    let responses = vec![page_in(&[43]), single(), single()];
    let (outcome, _) = change_with(&s, &to_next, responses).await;
    assert_eq!(outcome.unwrap(), ChangeOutcome::Missing);
    assert_eq!(sprint(&s), some("s43"));
}

#[tokio::test]
async fn tells_a_deleted_sprint_from_a_token_that_cannot_change_pages() {
    let s = in_sprint(&[42, 43]);
    let to_next = moving(&["s43"], Some("s44"));
    let missing = || refusal(404, "object_not_found");
    let read = || page_in(&[42, 43]);
    let responses = vec![read(), sprints_schema(), missing(), missing()];
    let (outcome, _) = change_with(&s, &to_next, responses).await;
    assert_eq!(outcome.unwrap(), ChangeOutcome::Missing);

    let refused = refusal(403, "restricted_resource");
    let responses = vec![read(), sprints_schema(), refused, page_in(&[])];
    let (outcome, _) = change_with(&s, &to_next, responses).await;
    assert_eq!(outcome.unwrap(), ChangeOutcome::NotAllowed);
    assert_eq!(sprint(&s), some("s43"));
}

#[tokio::test]
async fn refuses_an_older_sprint_or_one_that_notion_does_not_have() {
    let s = in_sprint(&[42, 43]);
    {
        let db = s.state.db().unwrap();
        db.execute(
            "INSERT INTO gone_sprint_pages (page_id) VALUES (?1)",
            [sprint_id(45).as_str()],
        )
        .unwrap();
        db.execute(
            "INSERT INTO sprints (id, name, start_day, end_day, created_at, updated_at)
             VALUES ('own', 'Mine', '2026-12-21', '2027-01-03', 0, 0)",
            [],
        )
        .unwrap();
    }
    for id in ["s41", "s45", "own", "unknown"] {
        let (outcome, _) = change_with(&s, &moving(&["s43"], Some(id)), Vec::new()).await;
        assert!(outcome.is_err(), "{id}");
    }
}
