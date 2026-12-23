use serde_json::{json, Value};

use super::*;
use crate::{
    commands::{
        chantiers::{
            self,
            tests::{group, setup as app, workspace, Setup, NOW},
        },
        planning, ticket_sync,
    },
    notion::{
        chantiers::tests::{database, schema_json as chantiers_json},
        sprints::tests::{schema_json, setup as sprints, sprint_id, sprint_json, SPRINTS},
        tickets::tests::{self as tickets, TICKETS},
    },
    testing::{ok, FakeServer, Response},
    workspaces,
};

const MINUTE: i64 = 60;
const DAY: i64 = 24 * 60 * MINUTE;

/// In Sprint 43.
const TODAY: &str = "2026-12-22";

/// Two-week sprints: 42 just ended, and 43 is the current one.
const DAYS: [(u32, &str, &str); 7] = [
    (42, "2026-12-07", "2026-12-20"),
    (43, "2026-12-21", "2027-01-03"),
    (44, "2027-01-04", "2027-01-17"),
    (45, "2027-01-18", "2027-01-31"),
    (46, "2027-02-01", "2027-02-14"),
    (47, "2027-02-15", "2027-02-28"),
    (48, "2027-03-01", "2027-03-14"),
];

/// Gets the sprints of the workspace from the database that Notion suggests, as the setup does.
pub(in crate::commands) async fn get_suggested(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
) {
    let found = choices(state, notion, secrets, None).await.unwrap();
    let columns = found.columns.expect("the database of the sprints");
    let suggested = columns.suggested.unwrap();
    let database = NotionSprints {
        data_source_id: found.data_source_id.unwrap(),
        title: columns.title,
        start_column: suggested.start,
        end_column: suggested.end,
    };
    let read = read(state, notion, secrets, database).await.unwrap();
    set(&mut state.db().unwrap(), &read, &today().unwrap(), NOW).unwrap();
}

pub(in crate::commands) fn keep_gone(db: &Connection, id: &str) {
    keep(db, id, NOW).unwrap();
}

fn day(day: &str) -> Day {
    day.to_string().try_into().unwrap()
}

fn all() -> Vec<Value> {
    DAYS.iter()
        .map(|(n, start, end)| sprint_json(*n, start, end))
        .collect()
}

/// `all()`, without the page of the `n`th sprint.
fn all_but(n: u32) -> Vec<Value> {
    let is_other = |page: &Value| page["id"] != json!(sprint_id(n).as_str());
    all().into_iter().filter(is_other).collect()
}

fn schema() -> Response {
    ok(schema_json().to_string())
}

fn answers(pages: Vec<Value>) -> Vec<Response> {
    vec![schema(), group(pages)]
}

async fn notion_with(responses: Vec<Response>) -> (Notion, FakeServer) {
    let server = FakeServer::serve(responses);
    (Notion::with_endpoint(&server.url).unwrap(), server)
}

/// Sets the database of the sprints of `s` on the day `today`, as Notion gives `pages`.
async fn set_with(s: &Setup, pages: Vec<Value>, today: &str) {
    let (notion, _server) = notion_with(answers(pages)).await;
    let read = read(&s.state, &notion, &s.secrets, sprints())
        .await
        .unwrap();
    set(&mut s.state.db().unwrap(), &read, &day(today), NOW).unwrap();
}

/// A workspace that gets its sprints from Notion.
pub(in crate::commands) async fn in_use() -> Setup {
    let s = app(workspace());
    set_with(&s, all(), TODAY).await;
    s
}

/// Refreshes the sprints of `s`, as Notion gives `responses`, which must all be asked for.
async fn refresh_with(
    s: &Setup,
    responses: Vec<Response>,
    reason: RefreshReason,
    now: i64,
) -> SprintsRefresh {
    let expected = responses.len();
    let (notion, server) = notion_with(responses).await;
    let now = Timestamp::from_second(now).unwrap();
    let outcome = refresh(&s.state, &notion, &s.secrets, reason, now, &day(TODAY)).await;
    assert_eq!(server.requests().len(), expected);
    outcome.unwrap()
}

async fn check(s: &Setup, pages: Vec<Value>) {
    let outcome = refresh_with(s, answers(pages), RefreshReason::Asked, NOW + 1).await;
    assert_eq!(outcome, read_all());
}

fn read_all() -> SprintsRefresh {
    SprintsRefresh {
        is_read: true,
        problem: None,
    }
}

#[derive(Debug, PartialEq)]
struct Row {
    id: String,
    name: String,
    goal: Option<String>,
    days: (String, String),
    page: Option<String>,
    updated: (i64, Option<String>),
}

/// The sprints that aren't deleted, the soonest first.
fn rows(s: &Setup) -> Vec<Row> {
    let db = s.state.db().unwrap();
    let mut statement = db
        .prepare("SELECT * FROM sprints WHERE deleted_at IS NULL ORDER BY start_day, id")
        .unwrap();
    let rows = statement.query_map([], |row| {
        Ok(Row {
            id: row.get("id")?,
            name: row.get("name")?,
            goal: row.get("goal")?,
            days: (row.get("start_day")?, row.get("end_day")?),
            page: row.get("notion_page_id")?,
            updated: (row.get("updated_at")?, row.get("updated_by")?),
        })
    });
    rows.unwrap().map(|row| row.unwrap()).collect()
}

fn names(s: &Setup) -> Vec<String> {
    rows(s).into_iter().map(|row| row.name).collect()
}

fn page_of(n: u32) -> Option<String> {
    Some(sprint_id(n).as_str().into())
}

/// The ID of the sprint of the `n`th page.
fn id_of(s: &Setup, n: u32) -> String {
    let mut rows = rows(s).into_iter();
    rows.find(|row| row.page == page_of(n)).unwrap().id
}

fn execute(s: &Setup, sql: &str) {
    s.state.db().unwrap().execute_batch(sql).unwrap();
}

/// A sprint only in todai.
fn insert_own(s: &Setup, id: &str, name: &str, start: &str, end: &str, created_at: i64) {
    s.state
        .db()
        .unwrap()
        .execute(
            "INSERT INTO sprints (id, name, goal, start_day, end_day, created_at, updated_at, updated_by)
             VALUES (?1, ?2, 'Ship it', ?3, ?4, ?5, 5, 'octocat')",
            (id, name, start, end, created_at),
        )
        .unwrap();
}

fn add_ticket(s: &Setup, id: &str, sprint_id: &str) {
    execute(
        s,
        &format!(
            "INSERT INTO tickets (id, title, sprint_id, position, created_at, updated_at)
             VALUES ('{id}', 'T', '{sprint_id}', '80', 0, 0)"
        ),
    );
}

/// Whether Notion still gives the page of the `n`th sprint, as the user sees it.
fn is_available(s: &Setup, n: u32) -> bool {
    let id = id_of(s, n);
    let sprints = planning::tests::query(&s.state.db().unwrap());
    let sprint = sprints.into_iter().find(|sprint| sprint.id == id).unwrap();
    sprint.notion.unwrap().is_available
}

#[tokio::test]
async fn the_current_sprint_and_the_next_three_are_created() {
    let s = in_use().await;
    let rows = rows(&s);
    let names: Vec<&str> = rows.iter().map(|row| &*row.name).collect();
    assert_eq!(names, ["Sprint 43", "Sprint 44", "Sprint 45", "Sprint 46"]);
    let first = &rows[0];
    assert_eq!(first.days, ("2026-12-21".into(), "2027-01-03".into()));
    assert_eq!((&first.page, &first.goal), (&page_of(43), &None));
    assert_eq!(first.updated, (NOW, None));
    // The one that a teammate gets too
    let created = "2026-12-01T09:00:00Z".parse().unwrap();
    let id = ItemId::of_notion_page(&sprint_id(43), created).unwrap();
    assert_eq!(first.id, id.as_str());

    let setup = chantiers::database_setup(&s.state.db().unwrap());
    let setup = setup.unwrap().unwrap().sprints.unwrap();
    assert_eq!(setup.database, sprints());
    assert!(setup.last_check.unwrap().has_columns);
}

#[tokio::test]
async fn the_third_next_sprint_is_created_once_one_starts() {
    let s = app(workspace());
    set_with(&s, all(), "2026-12-20").await;
    assert_eq!(names(&s).last().unwrap(), "Sprint 45");
    check(&s, all()).await;
    // The one that ended stays: its tickets tell what occurred.
    assert_eq!(
        names(&s),
        [
            "Sprint 42",
            "Sprint 43",
            "Sprint 44",
            "Sprint 45",
            "Sprint 46"
        ]
    );
}

#[tokio::test]
async fn a_sprint_of_the_same_days_becomes_the_one_of_notion() {
    let s = app(workspace());
    insert_own(&s, "past", "Before", "2026-12-07", "2026-12-20", 1);
    insert_own(&s, "newer", "Twin", "2027-01-04", "2027-01-17", 3);
    insert_own(&s, "older", "Mine", "2027-01-04", "2027-01-17", 2);
    insert_own(&s, "other", "Other", "2027-01-04", "2027-01-16", 1);
    add_ticket(&s, "t", "older");
    set_with(&s, all(), TODAY).await;

    let rows = rows(&s);
    let of = |id: &str| rows.iter().find(|row| row.id == id).unwrap();
    // Its goal and its tickets stay.
    let mine = of("older");
    assert_eq!((&*mine.name, &mine.page), ("Sprint 44", &page_of(44)));
    assert_eq!(mine.goal.as_deref(), Some("Ship it"));
    assert_eq!(mine.updated, (NOW, None));
    assert_eq!(of("past").page, page_of(42));
    for (id, name) in [("newer", "Twin"), ("other", "Other")] {
        let own = of(id);
        assert_eq!((&*own.name, &own.page), (name, &None));
        assert_eq!(own.updated, (5, Some("octocat".into())));
    }
    assert_eq!(rows.len(), 7);
}

#[tokio::test]
async fn a_preview_tells_what_would_change_and_changes_nothing() {
    let s = app(workspace());
    insert_own(&s, "a", "Mine", "2027-01-04", "2027-01-17", 2);
    let before = rows(&s);
    let preview_with = async |pages: Vec<Value>| -> Vec<(String, SprintChange)> {
        let (notion, _server) = notion_with(answers(pages)).await;
        let read = read(&s.state, &notion, &s.secrets, sprints())
            .await
            .unwrap();
        let found = preview(&mut s.state.db().unwrap(), &read, &day(TODAY), NOW).unwrap();
        found.into_iter().map(|it| (it.name, it.change)).collect()
    };
    let mut pages = all();
    pages.reverse();
    let linked = SprintChange::Linked {
        sprint_name: "Mine".into(),
    };
    assert_eq!(
        preview_with(pages).await,
        [
            ("Sprint 43".to_string(), SprintChange::New),
            ("Sprint 44".into(), linked),
            ("Sprint 45".into(), SprintChange::New),
            ("Sprint 46".into(), SprintChange::New),
        ]
    );
    assert_eq!(rows(&s), before);
    assert!(setup::load_sprints(&s.state.db().unwrap())
        .unwrap()
        .is_none());

    set_with(&s, all(), TODAY).await;
    let again = preview_with(all()).await;
    assert!(again
        .iter()
        .all(|(_, change)| *change == SprintChange::Known));
    assert_eq!(again.len(), 4);
    assert!(preview_with(vec![]).await.is_empty());
}

#[tokio::test]
async fn a_check_gives_the_name_and_the_days_of_the_pages_only() {
    let s = in_use().await;
    execute(
        &s,
        "UPDATE sprints SET goal = 'Ship it', updated_at = 5, updated_by = 'octocat'",
    );
    let mut pages = all();
    pages[1] = sprint_json(43, "2026-12-21", "2027-01-05");
    pages[1]["properties"]["Name"]["title"] = json!([{ "plain_text": " Holidays " }]);
    // Untitled, then without days, then reversed: as they last were
    pages[2]["properties"]["Name"]["title"] = json!([]);
    pages[3] = sprint_json(45, "", "");
    pages[4] = sprint_json(46, "2027-02-14", "2027-02-01");
    check(&s, pages).await;

    let rows = rows(&s);
    assert_eq!(rows[0].name, "Holidays");
    assert_eq!(rows[0].days, ("2026-12-21".into(), "2027-01-05".into()));
    assert_eq!(rows[0].goal.as_deref(), Some("Ship it"));
    assert_eq!(rows[0].updated, (NOW + 1, None));
    for (row, (n, start, end)) in rows[1..4].iter().zip(&DAYS[2..5]) {
        assert_eq!(row.name, format!("Sprint {n}"));
        assert_eq!(row.days, (start.to_string(), end.to_string()));
        // Nothing to share
        assert_eq!(row.updated, (5, Some("octocat".into())));
    }
}

#[tokio::test]
async fn an_unused_sprint_goes_away_with_its_page_and_comes_back() {
    let s = in_use().await;
    let before = id_of(&s, 44);
    check(&s, all_but(44)).await;
    assert_eq!(
        names(&s),
        ["Sprint 43", "Sprint 45", "Sprint 46", "Sprint 47"]
    );
    check(&s, all()).await;
    assert_eq!(id_of(&s, 44), before);
}

#[tokio::test]
async fn a_used_sprint_stays_without_its_page_until_the_user_decides() {
    let s = in_use().await;
    insert_own(&s, "mine", "Mine", "2026-11-01", "2026-11-14", 1);
    execute(
        &s,
        "UPDATE sprints SET goal = 'Ship it' WHERE start_day = '2027-01-18'",
    );
    let id = id_of(&s, 44);
    add_ticket(&s, "t", &id);
    let gone = || {
        let mut pages = all_but(44);
        pages.retain(|page| page["id"] != json!(sprint_id(45).as_str()));
        pages
    };
    let db = || s.state.db().unwrap();
    // Still in Notion
    assert!(keep(&db(), &id, NOW).is_err());
    assert!(planning::tests::delete(&db(), &id).is_err());

    check(&s, gone()).await;
    assert!(is_available(&s, 43) && !is_available(&s, 44) && !is_available(&s, 45));
    check(&s, all()).await;
    assert!(is_available(&s, 44) && is_available(&s, 45));

    check(&s, gone()).await;
    keep(&db(), &id, NOW).unwrap();
    let other = id_of(&s, 45);
    planning::tests::delete(&db(), &other).unwrap();
    let kept = rows(&s).into_iter().find(|row| row.id == id).unwrap();
    assert_eq!((&*kept.name, &kept.page), ("Sprint 44", &None));
    assert!(!names(&s).contains(&"Sprint 45".to_string()));

    // Both pages are back: the first one has the days of the sprint that was kept.
    check(&s, all()).await;
    assert_eq!((id_of(&s, 44), id_of(&s, 45)), (id, other));
}

#[tokio::test]
async fn a_check_that_misses_pages_deletes_nothing() {
    let s = in_use().await;
    let before = rows(&s);
    // One of them can't be read
    let mut pages = all_but(44);
    pages.push(json!({ "id": "?" }));
    check(&s, pages).await;
    assert_eq!(rows(&s), before);
    assert!(is_available(&s, 44));

    let stopped = vec![
        schema(),
        ok(json!({ "results": all_but(44), "has_more": true, "next_cursor": "next" }).to_string()),
        (503, Vec::new(), String::new()),
    ];
    let outcome = refresh_with(&s, stopped, RefreshReason::Asked, NOW + 2).await;
    assert_eq!(outcome.problem, Some(IntegrationProblem::Offline));
    assert_eq!(rows(&s), before);
}

#[tokio::test]
async fn a_missing_column_changes_nothing_and_is_remembered() {
    let s = in_use().await;
    let before = rows(&s);
    let mut schema = schema_json();
    schema["properties"].as_object_mut().unwrap().remove("End");
    let responses = vec![ok(schema.to_string())];
    let outcome = refresh_with(&s, responses, RefreshReason::Asked, NOW + 1).await;
    assert_eq!(outcome, read_all());
    assert_eq!(rows(&s), before);
    let has_columns = || {
        let setup = sprints_setup(&s.state.db().unwrap()).unwrap().unwrap();
        setup.last_check.unwrap().has_columns
    };
    assert!(!has_columns());
    check(&s, all()).await;
    assert!(has_columns());
}

#[tokio::test]
async fn how_old_the_last_check_can_be_depends_on_the_reason() {
    let s = in_use().await;
    use RefreshReason::{Asked, Daily, Shown};
    for (reason, age, is_due) in [
        (Shown, 5 * MINUTE - 1, false),
        (Shown, 5 * MINUTE, true),
        (Daily, 5 * MINUTE, false),
        (Daily, DAY - 1, false),
        (Daily, DAY, true),
        (Asked, 0, true),
        // Once the clock went back
        (Daily, -1, true),
    ] {
        execute(
            &s,
            &format!("UPDATE notion_sprint_state SET checked_at = {NOW}"),
        );
        let responses = if is_due { answers(all()) } else { vec![] };
        let outcome = refresh_with(&s, responses, reason, NOW + age).await;
        let expected = if is_due {
            read_all()
        } else {
            SprintsRefresh::default()
        };
        assert_eq!(outcome, expected, "{reason:?} after {age}");
    }

    // A teammate changed the setup.
    let mut other = sprints();
    other.title = "Iterations".into();
    setup::save_sprints(&s.state.db().unwrap(), Some(&other), NOW).unwrap();
    refresh_with(&s, answers(all()), Daily, NOW).await;
}

#[tokio::test]
async fn a_problem_keeps_the_sprints() {
    let s = in_use().await;
    let before = rows(&s);
    let unauthorized = (401, Vec::new(), r#"{"code":"unauthorized"}"#.to_string());
    let outcome = refresh_with(&s, vec![unauthorized], RefreshReason::Asked, NOW + 1).await;
    let refused = Some(IntegrationProblem::TokenRefused);
    assert_eq!((outcome.is_read, &outcome.problem), (false, &refused));
    assert_eq!(
        s.state.attention(Provider::Notion, &s.workspace_id),
        refused
    );

    let missing = (
        404,
        Vec::new(),
        r#"{"code":"object_not_found"}"#.to_string(),
    );
    let outcome = refresh_with(&s, vec![missing], RefreshReason::Asked, NOW + 1).await;
    assert_eq!(outcome.problem, Some(IntegrationProblem::failed(NO_ACCESS)));
    assert_eq!(rows(&s), before);

    // Without a connection, nothing is asked.
    workspaces::set_notion_account(&s.state.app_db(), &s.workspace_id, None).unwrap();
    let outcome = refresh_with(&s, vec![], RefreshReason::Asked, NOW + 1).await;
    assert_eq!(outcome, SprintsRefresh::default());
}

#[tokio::test]
async fn drops_what_was_read_once_the_setup_changed() {
    let s = std::sync::Arc::new(in_use().await);
    let changed = s.clone();
    let mut responses = answers(all_but(44)).into_iter();
    let server = FakeServer::answering(2, move |_| {
        if responses.len() == 1 {
            let mut db = changed.state.db().unwrap();
            chantiers::stop_database(&mut db, NOW).unwrap();
        }
        responses.next().unwrap()
    });
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let now = Timestamp::from_second(NOW + 1).unwrap();
    let reason = RefreshReason::Asked;
    let outcome = refresh(&s.state, &notion, &s.secrets, reason, now, &day(TODAY)).await;
    assert_eq!(outcome.unwrap(), SprintsRefresh::default());
    assert!(rows(&s).is_empty());
}

#[tokio::test]
async fn stopping_keeps_the_sprints_that_someone_used() {
    type Stop = fn(&mut Connection);
    let stops: [Stop; 3] = [
        |db| {
            let transaction = db.transaction().unwrap();
            stop(&transaction, NOW).unwrap();
            transaction.commit().unwrap();
        },
        |db| chantiers::stop_database(db, NOW).unwrap(),
        |db| {
            let mut other = database();
            other.data_source_id = TICKETS.to_string().try_into().unwrap();
            chantiers::set_database(db, other, NOW).unwrap();
        },
    ];
    for stop in stops {
        let s = in_use().await;
        let used = id_of(&s, 44);
        add_ticket(&s, "t", &used);
        execute(
            &s,
            "UPDATE sprints SET goal = 'Ship it' WHERE start_day = '2027-02-01'",
        );
        stop(&mut s.state.db().unwrap());
        assert_eq!(names(&s), ["Sprint 44", "Sprint 46"]);
        assert!(rows(&s).iter().all(|row| row.page.is_none()));
        assert!(sprints_setup(&s.state.db().unwrap()).unwrap().is_none());

        // They're found again later, whatever their new days for those that came from Notion.
        chantiers::set_database(&mut s.state.db().unwrap(), database(), NOW).unwrap();
        execute(
            &s,
            "UPDATE sprints SET end_day = '2027-01-10' WHERE start_day = '2027-01-04'",
        );
        set_with(&s, all(), TODAY).await;
        assert_eq!(id_of(&s, 44), used);
        assert_eq!(names(&s).len(), 4);
    }
}

#[tokio::test]
async fn another_database_replaces_the_sprints_that_nobody_used() {
    let s = in_use().await;
    let mut other = sprints();
    other.data_source_id = TICKETS.to_string().try_into().unwrap();
    let pages = vec![sprint_json(7, "2026-12-21", "2027-01-08")];
    let (notion, _server) = notion_with(answers(pages)).await;
    let read = read(&s.state, &notion, &s.secrets, other).await.unwrap();
    set(&mut s.state.db().unwrap(), &read, &day(TODAY), NOW).unwrap();
    assert_eq!(names(&s), ["Sprint 7"]);
}

#[tokio::test]
async fn a_linked_sprint_without_a_database_is_the_users() {
    let s = in_use().await;
    // E.g. a teammate stopped while another one got a new sprint
    execute(&s, "UPDATE notion_database SET sprints = NULL");
    assert!(!is_available(&s, 43));
    let id = id_of(&s, 43);
    keep(&s.state.db().unwrap(), &id, NOW).unwrap();
}

/// The setup choices of `s`, as Notion gives `responses`, which must all be asked for.
async fn choices_with(s: &Setup, id: Option<&str>, responses: Vec<Value>) -> SprintSetupChoices {
    let expected = responses.len();
    let responses = responses.into_iter().map(|it| ok(it.to_string()));
    let (notion, server) = notion_with(responses.collect()).await;
    let id = id.map(|id| id.to_string().try_into().unwrap());
    let found = choices(&s.state, &notion, &s.secrets, id).await.unwrap();
    assert_eq!(server.requests().len(), expected);
    found
}

fn relation(id: &str, to: &str) -> Value {
    json!({ "id": id, "type": "relation", "relation": { "data_source_id": to } })
}

const OTHER: &str = "1b2c3d4e-0f6a-4b8c-9d0e-1f2a3b4c5d77";

#[tokio::test]
async fn the_choices_suggest_the_database_of_the_sprints() {
    let s = app(workspace());
    let mut chantiers = chantiers_json();
    chantiers["properties"]["Clients"] = relation("cL", OTHER);
    chantiers["properties"]["Sprints"] = relation("sP", SPRINTS);
    let found = choices_with(&s, None, vec![chantiers.clone(), schema_json()]).await;
    let names: Vec<&str> = found.databases.iter().map(|it| &*it.name).collect();
    assert_eq!(names, ["Sprints", "Clients"]);
    assert_eq!(found.data_source_id.as_ref().unwrap().as_str(), SPRINTS);
    let suggested = found.columns.unwrap().suggested.unwrap();
    assert_eq!(suggested.start, sprints().start_column);
    assert_eq!(suggested.end, sprints().end_column);

    // The user picks another one.
    let other = json!({ "title": [], "properties": { "When": { "id": "wH", "type": "date" } } });
    let found = choices_with(&s, Some(OTHER), vec![chantiers, other]).await;
    assert_eq!(found.data_source_id.unwrap().as_str(), OTHER);
    assert_eq!(found.columns.unwrap().dates[0].name, "When");
}

#[tokio::test]
async fn the_tickets_can_be_the_only_ones_related_to_the_sprints() {
    let s = app(workspace());
    let mut chantiers = chantiers_json();
    // Not synced, but named so
    chantiers["properties"]["All tickets"] = relation("tI", TICKETS);
    let mut of_tickets = tickets::schema_json();
    of_tickets["properties"]["Sprint"] = relation("sP", SPRINTS);
    let responses = vec![chantiers, of_tickets, schema_json()];
    let found = choices_with(&s, None, responses).await;
    assert_eq!(found.data_source_id.unwrap().as_str(), SPRINTS);
}

#[tokio::test]
async fn without_a_usual_name_the_databases_with_a_date_are_the_choices() {
    let s = app(workspace());
    let mut chantiers = chantiers_json();
    chantiers["properties"]["Clients"] = relation("cL", OTHER);
    chantiers["properties"]["Planning"] = relation("pL", SPRINTS);
    let clients = json!({ "title": [], "properties": {} });
    let mut dated = schema_json();
    dated["title"] = json!([{ "plain_text": "Iterations" }]);
    let responses = vec![chantiers.clone(), clients.clone(), dated.clone()];
    let found = choices_with(&s, None, responses).await;
    assert_eq!((found.data_source_id, found.columns), (None, None));
    let names: Vec<&str> = found.databases.iter().map(|it| &*it.name).collect();
    assert_eq!(names, ["Planning"]);

    // The title of the database tells it.
    dated["title"] = json!([{ "plain_text": "Our sprints" }]);
    let found = choices_with(&s, None, vec![chantiers, clients.clone(), dated]).await;
    assert_eq!(found.data_source_id.unwrap().as_str(), SPRINTS);

    // Nothing related to sprints
    let found = choices_with(&s, None, vec![chantiers_json()]).await;
    assert!(found.databases.is_empty());
}

#[tokio::test]
async fn the_sprints_need_the_database_of_the_chantiers() {
    let s = app(workspace());
    chantiers::stop_database(&mut s.state.db().unwrap(), NOW).unwrap();
    let (notion, _server) = notion_with(answers(all())).await;
    assert!(choices(&s.state, &notion, &s.secrets, None).await.is_err());
    let read = read(&s.state, &notion, &s.secrets, sprints())
        .await
        .unwrap();
    assert!(set(&mut s.state.db().unwrap(), &read, &day(TODAY), NOW).is_err());
    assert!(rows(&s).is_empty());
}

/// A workspace that gets its sprints from Notion, with the synced tickets 1 and 2, and the regular ticket `mine` with a
/// link to the page of the ticket 3. The links don't tell the sprints yet.
async fn with_tickets() -> Setup {
    use ticket_sync::tests::{insert_regular, start_with, ticket, two_chantiers};
    let mut db = two_chantiers();
    start_with(&mut db, 1, vec![ticket(1), ticket(2)]);
    insert_regular(&db, "mine", 3);
    db.execute(
        "UPDATE tickets SET completed_at = NULL WHERE id = 'mine'",
        [],
    )
    .unwrap();
    let s = app(db);
    set_with(&s, all(), TODAY).await;
    s
}

/// The sprints that each ticket is in, as its page tells.
fn told_sprints(s: &Setup) -> Vec<(String, String)> {
    let db = s.state.db().unwrap();
    let mut statement = db
        .prepare(
            "SELECT title, name FROM ticket_sprint_pages
             JOIN tickets ON tickets.id = ticket_id JOIN sprints ON sprints.id = ticket_sprint_pages.sprint_id
             ORDER BY title, name",
        )
        .unwrap();
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
    rows.unwrap().map(|row| row.unwrap()).collect()
}

#[tokio::test]
async fn a_check_also_tells_which_sprints_the_tickets_of_the_user_are_in() {
    use tickets::{in_sprints, ticket_json, with_sprints};
    let s = with_tickets().await;
    assert!(told_sprints(&s).is_empty());
    let mut responses = answers(all());
    let related = with_sprints(tickets::schema_json());
    responses.push(ok(related.to_string()));
    let mut renamed = in_sprints(ticket_json(1, &[]), &[43, 44, 48]);
    renamed["properties"]["Name"]["title"] = json!([{ "plain_text": "Renamed" }]);
    responses.push(group(vec![
        renamed,
        in_sprints(ticket_json(3, &[]), &[44]),
        // Unknown to todai: not created
        in_sprints(ticket_json(9, &[]), &[43]),
    ]));
    let (notion, server) = notion_with(responses).await;
    let now = Timestamp::from_second(NOW + 1).unwrap();
    let reason = RefreshReason::Asked;
    let outcome = refresh(&s.state, &notion, &s.secrets, reason, now, &day(TODAY)).await;
    assert_eq!(outcome.unwrap(), read_all());

    let requests = server.requests();
    let body: Value = serde_json::from_str(&requests[3].body).unwrap();
    let in_one = &body["filter"]["and"][1]["or"];
    let asked = |n| in_one.to_string().contains(sprint_id(n).as_str());
    assert_eq!(
        [42, 43, 44, 45, 46, 47].map(asked),
        [false, true, true, true, true, false]
    );

    let told = |title: &str, n: u32| (title.to_string(), format!("Sprint {n}"));
    assert_eq!(
        told_sprints(&s),
        [told("Mine", 44), told("Renamed", 43), told("Renamed", 44)]
    );
    let count: u32 = s
        .state
        .db()
        .unwrap()
        .query_row("SELECT COUNT(*) FROM tickets", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 3);
}

#[tokio::test]
async fn a_problem_with_the_tickets_keeps_what_the_sprints_tell() {
    let s = with_tickets().await;
    let mut pages = all();
    pages[1]["properties"]["Name"]["title"] = json!([{ "plain_text": "Holidays" }]);
    let mut responses = answers(pages);
    responses.push((503, Vec::new(), String::new()));
    let outcome = refresh_with(&s, responses, RefreshReason::Asked, NOW + 1).await;
    assert!(outcome.is_read);
    assert_eq!(outcome.problem, Some(IntegrationProblem::Offline));
    assert_eq!(names(&s)[0], "Holidays");

    // Not related to the sprints
    let mut responses = answers(all());
    responses.push(ok(tickets::schema_json().to_string()));
    let outcome = refresh_with(&s, responses, RefreshReason::Asked, NOW + 2).await;
    assert_eq!(outcome, read_all());
}

/// Sets the sprints of a real database, as todai suggests it, then checks them with the tickets of the user: only read,
/// for a workspace in memory. Prints how many there are, and how long it took, but none of them. To run as
/// `real_notion_gives_the_pages_of_a_database`, with the ID of a Notion user who has tickets in these sprints in
/// `TODAI_TEST_NOTION_USER` if the owner of the token has none.
#[tokio::test]
#[ignore = "reads a database of notion.com with a token of the user's login keychain"]
async fn real_notion_gives_the_sprints_and_their_tickets() {
    use std::time::Instant;

    use crate::{
        commands::{chantier_refresh::tests::TokenOf, sprint_offers::offers, tickets::Me},
        notion::{client::tests::real_database, KEYCHAIN_SERVICE},
        secrets::Keychain,
    };

    let variable = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("Set {name}"));
    let id = variable("TODAI_TEST_NOTION_WORKSPACE");
    let secrets = TokenOf {
        keychain: Keychain::new(KEYCHAIN_SERVICE),
        workspace_id: id.clone(),
    };
    let notion = Notion::new().unwrap();
    let title = variable("TODAI_TEST_NOTION_DATABASE");
    let chantiers = real_database(&notion, &secrets, &id, &title).await;

    let schema_of = async |id: &DataSourceId| {
        let schema = notion.fresh_schema(&secrets, "", id.as_str()).await;
        schema.unwrap().unwrap()
    };
    let schema = schema_of(&chantiers.data_source_id).await;
    let found = setup::ticket_databases(&schema, &chantiers).remove(0);
    let schema = schema_of(&found.data_source_id).await;
    let columns = setup::ticket_columns(schema, &found, &chantiers, None, None);
    let of_tickets = columns.confirmed(&found.data_source_id).unwrap();

    let db = workspace();
    setup::save(&db, Some(&chantiers), NOW).unwrap();
    setup::save_tickets(&db, Some(&of_tickets), NOW).unwrap();
    let s = app(db);
    let mut account = notion.account(&secrets, &id).await.unwrap();
    if let Ok(user_id) = std::env::var("TODAI_TEST_NOTION_USER") {
        account.user_id = user_id;
    }
    workspaces::set_notion_account(&s.state.app_db(), &s.workspace_id, Some(&account)).unwrap();

    let timer = Instant::now();
    let found = choices(&s.state, &notion, &secrets, None).await.unwrap();
    println!(
        "{} databases in {:?}",
        found.databases.len(),
        timer.elapsed()
    );
    let columns = found.columns.expect("the database of the sprints");
    let suggested = columns.suggested.unwrap();
    let database = NotionSprints {
        data_source_id: found.data_source_id.unwrap(),
        title: columns.title,
        start_column: suggested.start,
        end_column: suggested.end,
    };

    let today = today().unwrap();
    let timer = Instant::now();
    let read = read(&s.state, &notion, &secrets, database).await.unwrap();
    println!("{} sprints in {:?}", read.pages.len(), timer.elapsed());
    set(&mut s.state.db().unwrap(), &read, &today, NOW).unwrap();
    println!("{} created", rows(&s).len());
    assert!((1..=4).contains(&rows(&s).len()));

    // The tickets of the user in these sprints, without a sprint in todai
    let pages: Vec<PageId> = arriving(&read.pages, &today)
        .into_iter()
        .map(|(page, _)| page.page_id.clone())
        .collect();
    let asked = AskedTickets {
        of: TicketsOf::Sprints {
            page_ids: &pages,
            user_id: &account.user_id,
        },
        sprints: Some(&read.setup.data_source_id),
        teams: &[],
        needed_team: None,
    };
    let timer = Instant::now();
    let answer = notion.fetch_tickets(&secrets, &id, &of_tickets, asked, |_| {});
    let answer = answer.await.unwrap();
    let TicketsAnswer::Found { tickets, .. } = answer else {
        panic!("{answer:?}");
    };
    println!("{} tickets in {:?}", tickets.len(), timer.elapsed());
    assert!(!tickets.is_empty(), "This user has none in these sprints");
    for (n, ticket) in tickets.iter().enumerate() {
        let db = s.state.db().unwrap();
        let id = format!("t{n}");
        db.execute(
            "INSERT INTO tickets (id, title, position, completed_at, created_at, updated_at)
             VALUES (?1, 'T', ?2, ?3, 5, 5)",
            (
                &id,
                format!("{n:04x}80"),
                ticket.page.is_finished.then_some(5),
            ),
        )
        .unwrap();
        db.execute(
            "INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, created_at)
             VALUES (?1, ?1, 'https://www.notion.so/' || ?2, 'notion', ?2, 5)",
            (&id, ticket.page.page_id.as_str()),
        )
        .unwrap();
    }

    let timer = Instant::now();
    let asked = RefreshReason::Asked;
    let outcome = refresh(&s.state, &notion, &secrets, asked, Timestamp::now(), &today).await;
    println!("Check in {:?}", timer.elapsed());
    assert_eq!(outcome.unwrap(), read_all());

    let me = Me::load(&s.state.app_db()).unwrap();
    let timer = Instant::now();
    let found = offers(&s.state.db().unwrap(), &me, &today).unwrap();
    let counts: Vec<usize> = found.iter().map(|offer| offer.tickets.len()).collect();
    println!("{counts:?} offered in {:?}", timer.elapsed());
    let incomplete = tickets.iter().filter(|it| !it.page.is_finished).count();
    assert_eq!(counts.iter().sum::<usize>(), incomplete);
}
