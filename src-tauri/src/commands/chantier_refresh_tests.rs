use serde_json::{json, Value};

use super::*;
use crate::{
    commands::chantiers::{
        self,
        tests::{
            count, finished, group, import, import_of, insert_chantier, page, raw_page, rows,
            seconds, setup, workspace, Setup, NOW,
        },
    },
    notion::chantiers::tests::{database, schema_json},
    testing::{ok, FakeServer, Response},
};

const MINUTE: i64 = 60;
const DAY: i64 = 24 * 60 * MINUTE;

fn at(seconds: i64) -> Timestamp {
    Timestamp::from_second(seconds).unwrap()
}

fn schema() -> Response {
    ok(schema_json().to_string())
}

fn missing() -> Response {
    (404, Vec::new(), r#"{"code":"object_not_found"}"#.into())
}

/// `page` once its status is `id`.
fn with_status(mut page: Value, id: &str) -> Value {
    page["properties"]["Status"]["select"]["id"] = json!(id);
    page
}

/// Refreshes the chantiers of `s` at `now`, as Notion gives `responses`, which must all be asked for.
async fn refresh_with(
    s: &Setup,
    responses: Vec<Response>,
    force: bool,
    now: i64,
) -> (ChantiersRefresh, Vec<crate::testing::Request>) {
    let expected = responses.len();
    let server = FakeServer::serve(responses);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let outcome = refresh(&s.state, &notion, &s.secrets, force, at(now))
        .await
        .unwrap();
    let requests = server.requests();
    assert_eq!(requests.len(), expected);
    (outcome, requests)
}

fn read() -> ChantiersRefresh {
    ChantiersRefresh {
        is_read: true,
        problem: None,
    }
}

fn setup_of(s: &Setup) -> chantiers::DatabaseSetup {
    database_setup(&s.state.db().unwrap()).unwrap().unwrap()
}

/// The titles of the pages that are suggested.
fn suggested(s: &Setup) -> Vec<String> {
    let pages = setup_of(s).suggestions.into_iter();
    pages.map(|page| page.title).collect()
}

#[tokio::test]
async fn reads_everything_first_then_what_changed_then_everything_each_day() {
    let mut db = workspace();
    import(&mut db, vec![(page(1, "Export"), None)]).unwrap();
    let s = setup(db);
    let all = || vec![schema(), group(vec![raw_page(1, "Export")])];

    let (outcome, requests) = refresh_with(&s, all(), false, NOW).await;
    assert_eq!(outcome, read());
    let filter = |requests: &[crate::testing::Request]| {
        let query: Value = serde_json::from_str(&requests[1].body).unwrap();
        query["filter"].clone()
    };
    assert_eq!(filter(&requests), Value::Null);

    // Just read
    let (outcome, _) = refresh_with(&s, vec![], false, NOW + 5 * MINUTE - 1).await;
    assert_eq!(outcome, ChantiersRefresh::default());

    let changed = vec![schema(), group(vec![])];
    let (outcome, requests) = refresh_with(&s, changed, false, NOW + 5 * MINUTE).await;
    assert_eq!(outcome, read());
    // A minute earlier than the last time, as Notion rounds it
    let since = at(NOW - MINUTE).to_string();
    assert_eq!(filter(&requests)["last_edited_time"]["on_or_after"], since);

    let (_, requests) = refresh_with(&s, all(), true, NOW + 6 * MINUTE).await;
    assert_eq!(filter(&requests), Value::Null);
    let (_, requests) = refresh_with(&s, all(), false, NOW + 6 * MINUTE + DAY).await;
    assert_eq!(filter(&requests), Value::Null);
}

#[tokio::test]
async fn another_setup_or_a_clock_that_went_back_reads_everything() {
    let mut db = workspace();
    import(&mut db, vec![(page(1, "Export"), None)]).unwrap();
    let s = setup(db);
    let all = || vec![schema(), group(vec![raw_page(1, "Export")])];
    refresh_with(&s, all(), false, NOW).await;
    let mut other = database();
    other.lead_column = None;
    setup::save(&s.state.db().unwrap(), Some(&other), NOW).unwrap();
    refresh_with(&s, all(), false, NOW + 1).await;
    refresh_with(&s, all(), false, NOW - DAY).await;
}

#[tokio::test]
async fn gives_the_name_and_the_completion_of_a_page_to_its_chantier() {
    let mut db = workspace();
    let picked = vec![
        (page(1, "A"), None),
        (page(2, "B"), None),
        (finished(page(3, "C")), None),
    ];
    import(&mut db, picked).unwrap();
    db.execute(
        "UPDATE chantiers SET description = 'Notes', color = 7, updated_at = 5, updated_by = 'octocat'",
        [],
    )
    .unwrap();
    let s = setup(db);
    let pages = group(vec![
        // Renamed and finished, the same, not finished anymore
        with_status(raw_page(1, "A2"), "f0c1"),
        raw_page(2, "B"),
        raw_page(3, " "),
    ]);
    refresh_with(&s, vec![schema(), pages], false, NOW).await;

    let rows = rows(&s.state.db().unwrap());
    let facts: Vec<_> = rows
        .iter()
        .map(|row| (&*row.name, row.completed_at, row.updated.clone()))
        .collect();
    let edited = seconds("2026-12-20T10:12:00Z");
    assert_eq!(
        facts,
        [
            ("A2", Some(edited), (NOW, None)),
            // Nothing to share
            ("B", None, (5, Some("octocat".into()))),
            // An untitled page keeps the last name
            ("C", None, (NOW, None)),
        ]
    );
    for row in &rows {
        assert_eq!((row.description.as_deref(), row.color), (Some("Notes"), 7));
    }

    // Still finished, edited later: completed when it first was
    let mut later = with_status(raw_page(1, "A2"), "f0c1");
    later["last_edited_time"] = json!("2026-12-21T10:12:00.000Z");
    refresh_with(&s, vec![schema(), group(vec![later])], false, NOW + DAY / 2).await;
    assert_eq!(
        self::rows(&s.state.db().unwrap())[0].completed_at,
        Some(edited)
    );
}

#[tokio::test]
async fn a_full_check_finds_the_pages_that_are_gone_then_back() {
    let mut db = workspace();
    let picked = (1..=4).map(|n| (page(n, &n.to_string()), None)).collect();
    import(&mut db, picked).unwrap();
    let s = setup(db);
    let mut in_trash = raw_page(2, "2");
    in_trash["in_trash"] = json!(true);
    let mut moved = raw_page(3, "3");
    moved["parent"]["data_source_id"] = json!("other");
    let responses = vec![
        schema(),
        group(vec![]),
        // Notion's list missed the last one
        missing(),
        ok(in_trash.to_string()),
        ok(moved.to_string()),
        ok(raw_page(4, "4 again").to_string()),
    ];
    refresh_with(&s, responses, false, NOW).await;
    let unavailable = || -> i64 {
        let db = s.state.db().unwrap();
        let sql = "SELECT COUNT(*) FROM chantier_pages WHERE fetch_error = 'no_access' AND snapshot IS NOT NULL";
        db.query_row(sql, [], |row| row.get(0)).unwrap()
    };
    assert_eq!(unavailable(), 3);
    let names: Vec<String> = rows(&s.state.db().unwrap())
        .into_iter()
        .map(|row| row.name)
        .collect();
    assert_eq!(names, ["1", "2", "3", "4 again"]);

    // A quick check doesn't ask for them, unless they changed
    let quick = vec![schema(), group(vec![raw_page(1, "1")])];
    refresh_with(&s, quick, false, NOW + 5 * MINUTE).await;
    assert_eq!(unavailable(), 2);
    let all = group((1..=4).map(|n| raw_page(n, "Back")).collect());
    refresh_with(&s, vec![schema(), all], true, NOW + 6 * MINUTE).await;
    assert_eq!(unavailable(), 0);
}

#[tokio::test]
async fn any_check_asks_for_the_pages_that_a_teammate_added() {
    let s = setup(workspace());
    refresh_with(&s, vec![schema(), group(vec![])], false, NOW).await;
    {
        let db = s.state.db().unwrap();
        insert_chantier(&db, "pulled", "Pulled");
        let page_id = page(1, "").page_id;
        db.execute(
            "UPDATE chantiers SET notion_page_id = ?1",
            [page_id.as_str()],
        )
        .unwrap();
    }
    let responses = vec![
        schema(),
        group(vec![]),
        ok(raw_page(1, "Pulled").to_string()),
    ];
    refresh_with(&s, responses, false, NOW + 5 * MINUTE).await;
    assert_eq!(count(&s.state.db().unwrap(), "chantier_pages"), 1);
}

#[tokio::test]
async fn keeps_what_was_read_before_a_problem_and_reads_everything_again() {
    let mut db = workspace();
    let picked = vec![(page(1, "A"), None), (page(2, "B"), None)];
    import(&mut db, picked).unwrap();
    let s = setup(db);
    let both = || vec![schema(), group(vec![raw_page(1, "A"), raw_page(2, "B")])];
    refresh_with(&s, both(), false, NOW - MINUTE).await;
    let failure = (500, Vec::new(), String::new());
    let responses = vec![schema(), group(vec![raw_page(1, "A2")]), failure];
    let (outcome, _) = refresh_with(&s, responses, true, NOW).await;
    assert!(outcome.is_read);
    assert_eq!(outcome.problem, Some(IntegrationProblem::Offline));
    assert_eq!(rows(&s.state.db().unwrap())[0].name, "A2");
    let all = vec![schema(), group(vec![raw_page(1, "A2"), raw_page(2, "B")])];
    refresh_with(&s, all, false, NOW + 1).await;
}

#[tokio::test]
async fn a_problem_changes_nothing() {
    let mut db = workspace();
    import(&mut db, vec![(page(1, "A"), None)]).unwrap();
    let s = setup(db);
    let before = rows(&s.state.db().unwrap());
    let refusal = (401, Vec::new(), r#"{"code":"unauthorized"}"#.to_string());
    let (outcome, _) = refresh_with(&s, vec![refusal], false, NOW).await;
    let refused = Some(IntegrationProblem::TokenRefused);
    assert_eq!(
        outcome,
        ChantiersRefresh {
            is_read: false,
            problem: refused.clone()
        }
    );
    assert_eq!(
        s.state.attention(Provider::Notion, &s.workspace_id),
        refused
    );
    // As for a database that the token can't read
    let (outcome, _) = refresh_with(&s, vec![missing()], false, NOW).await;
    assert!(!outcome.is_read && outcome.problem.is_some());
    assert_eq!(rows(&s.state.db().unwrap()), before);
    assert_eq!(setup_of(&s).last_check, None);
}

#[tokio::test]
async fn drops_what_was_read_once_the_workspace_or_the_database_changed() {
    type Change = fn(&Setup);
    let changes: [Change; 3] = [
        |s| chantiers::stop_database(&mut s.state.db().unwrap(), NOW).unwrap(),
        |s| {
            workspaces::set_notion_account(&s.state.app_db(), &s.workspace_id, None).unwrap();
        },
        |s| {
            let app_db = s.state.app_db();
            let path = s.dir.path().join("other.sqlite3");
            let (other, _) = workspaces::create(&app_db, "Other", &path, NOW).unwrap();
            workspaces::set_active(&app_db, &other.id, NOW).unwrap();
        },
    ];
    for change in changes {
        let mut db = workspace();
        import(&mut db, vec![(page(1, "A"), None)]).unwrap();
        let s = std::sync::Arc::new(setup(db));
        let changed = s.clone();
        let mut responses = vec![schema(), group(vec![raw_page(1, "A2")])].into_iter();
        let mut left = 2;
        let server = FakeServer::answering(2, move |_| {
            left -= 1;
            if left == 0 {
                change(&changed);
            }
            responses.next().unwrap()
        });
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let outcome = refresh(&s.state, &notion, &s.secrets, false, at(NOW))
            .await
            .unwrap();
        assert_eq!(outcome, ChantiersRefresh::default());
        assert_eq!(rows(&s.state.db().unwrap())[0].name, "A");
    }
}

#[tokio::test]
async fn does_nothing_without_a_database_or_a_connection() {
    let s = setup(workspace());
    workspaces::set_notion_account(&s.state.app_db(), &s.workspace_id, None).unwrap();
    let (outcome, _) = refresh_with(&s, vec![], true, NOW).await;
    assert_eq!(outcome, ChantiersRefresh::default());
    let s = setup(workspace());
    chantiers::stop_database(&mut s.state.db().unwrap(), NOW).unwrap();
    refresh_with(&s, vec![], true, NOW).await;
}

#[tokio::test]
async fn keeps_the_statuses_once_their_column_is_gone() {
    let mut db = workspace();
    import(&mut db, vec![(finished(page(1, "A")), None)]).unwrap();
    let s = setup(db);
    let mut without = schema_json();
    let mut renamed = without["properties"]["Type"].take();
    renamed["id"] = json!("ty");
    let columns = without["properties"].as_object_mut().unwrap();
    columns.remove("Type");
    columns.remove("Status");
    columns.insert("Kind".into(), renamed);
    let mut page = raw_page(1, "A");
    page["properties"].as_object_mut().unwrap().remove("Status");
    let responses = vec![ok(without.to_string()), group(vec![page])];
    refresh_with(&s, responses, false, NOW).await;

    let check = setup_of(&s).last_check.unwrap();
    assert_eq!((check.checked_at, check.statuses), (at(NOW), None));
    let names: Vec<&str> = check.columns.iter().map(|it| &*it.name).collect();
    assert_eq!(names, ["Kind", "Lead", "Due", "Tickets"]);
    let db = s.state.db().unwrap();
    let kept = snapshot(&db, &self::page(1, "").page_id).unwrap().unwrap();
    assert_eq!(kept.status.unwrap().id, "f0c1");
    assert!(rows(&db)[0].completed_at.is_some());
}

/// A workspace whose last import, of the page 1, showed the pages that are being done (`w2`).
fn with_filters(suggests: bool) -> Setup {
    let mut db = workspace();
    let mut import = import_of(vec![(page(1, "Imported"), None)]);
    import.seen = vec![page(1, "").page_id, page(2, "").page_id];
    import.filters.status_ids = vec![Some("w2".into())];
    import.suggests = suggests;
    chantiers::import_pages(&mut db, &import, NOW).unwrap();
    setup(db)
}

fn all_pages() -> Vec<Response> {
    let pages = vec![
        raw_page(1, "Imported"),
        raw_page(2, "Seen"),
        raw_page(3, "New"),
        with_status(raw_page(4, "Planned"), "w1"),
    ];
    vec![schema(), group(pages)]
}

#[tokio::test]
async fn suggests_the_pages_that_start_to_match_the_filters() {
    let s = with_filters(true);
    refresh_with(&s, all_pages(), false, NOW).await;
    assert_eq!(suggested(&s), ["New"]);

    // The first one doesn't match anymore, the other one starts to
    let changed = vec![
        schema(),
        group(vec![
            with_status(raw_page(3, "New"), "f0c1"),
            raw_page(4, "Planned"),
        ]),
    ];
    refresh_with(&s, changed, false, NOW + 5 * MINUTE).await;
    assert_eq!(suggested(&s), ["Planned"]);
    // Kept while nothing changes, then gone with its page
    let nothing = || vec![schema(), group(vec![])];
    refresh_with(&s, nothing(), false, NOW + 10 * MINUTE).await;
    assert_eq!(suggested(&s), ["Planned"]);
    let mut left = all_pages();
    left[1] = group(vec![raw_page(1, "Imported")]);
    refresh_with(&s, left, true, NOW + 11 * MINUTE).await;
    assert_eq!(suggested(&s), [""; 0]);
}

#[tokio::test]
async fn suggests_nothing_dismissed_deleted_unlinked_or_without_the_choice() {
    let s = with_filters(false);
    refresh_with(&s, all_pages(), false, NOW).await;
    assert_eq!(suggested(&s), [""; 0]);

    let s = with_filters(true);
    refresh_with(&s, all_pages(), false, NOW).await;
    mark_seen(&s.state.db().unwrap(), &page(3, "").page_id, NOW).unwrap();
    assert_eq!(suggested(&s), [""; 0]);

    // The user deleted its chantier
    let s = with_filters(true);
    {
        let db = s.state.db().unwrap();
        db.execute_batch("UPDATE chantiers SET deleted_at = 1; DELETE FROM notion_seen_pages")
            .unwrap();
    }
    refresh_with(&s, all_pages(), false, NOW).await;
    assert_eq!(suggested(&s), ["New", "Seen"]);

    // Its chantier is still here, only unlinked
    let s = with_filters(true);
    {
        let mut db = s.state.db().unwrap();
        db.execute("DELETE FROM notion_seen_pages", []).unwrap();
        chantiers::stop_database(&mut db, NOW).unwrap();
        chantiers::set_database(&mut db, database(), NOW).unwrap();
    }
    refresh_with(&s, all_pages(), false, NOW).await;
    assert_eq!(suggested(&s), ["New", "Seen"]);
}

#[test]
fn filters_match_as_in_the_import_window() {
    let page = page(1, "Export");
    let mut without = page.clone();
    without.status = None;
    without.leads.clear();
    let filters =
        |statuses: &[Option<&str>], kind: Option<&str>, lead: Option<&str>| ChantierFilters {
            status_ids: statuses.iter().map(|id| id.map(String::from)).collect(),
            type_id: kind.map(String::from),
            lead_id: lead.map(String::from),
        };
    for (filters, matches) in [
        (filters(&[], None, None), (true, true)),
        (filters(&[Some("w2")], None, None), (true, false)),
        (filters(&[Some("w1"), None], None, None), (false, true)),
        (filters(&[], Some("t2"), None), (true, true)),
        (filters(&[], Some("t3"), None), (false, false)),
        (filters(&[], None, Some("u2")), (true, false)),
        (filters(&[], None, Some("none")), (false, true)),
        (
            filters(&[Some("w2")], Some("t1"), Some("u3")),
            (false, false),
        ),
    ] {
        let found = (filters.matches(&page), filters.matches(&without));
        assert_eq!(found, matches, "{filters:?}");
    }
}

/// The user's login keychain, as if the token of `workspace_id` was that of any workspace.
pub(in crate::commands) struct TokenOf {
    pub keychain: Keychain,
    pub workspace_id: String,
}

impl SecretStore for TokenOf {
    async fn get(&self, _: &str) -> Result<Option<String>> {
        self.keychain.get(&self.workspace_id).await
    }

    async fn set(&self, _: &str, _: &str) -> Result<()> {
        unreachable!("only reads")
    }

    async fn delete(&self, _: &str) -> Result<bool> {
        unreachable!("only reads")
    }
}

/// A full check, then a quick one, of a real database: only read, for a workspace in memory. Prints how many chantiers
/// have each value, and how long it took, but none of them. To run as `real_notion_gives_the_pages_of_a_database`.
#[tokio::test]
#[ignore = "reads a database of notion.com with a token of the user's login keychain"]
async fn real_notion_keeps_chantiers_up_to_date() {
    use std::time::Instant;

    use crate::{
        links::{
            notion::NotionRef,
            snapshot::{ItemResult, LinkSnapshot},
        },
        notion::{client::tests::real_database, KEYCHAIN_SERVICE},
    };

    let variable = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("Set {name}"));
    let id = variable("TODAI_TEST_NOTION_WORKSPACE");
    let secrets = TokenOf {
        keychain: Keychain::new(KEYCHAIN_SERVICE),
        workspace_id: id.clone(),
    };
    let notion = Notion::new().unwrap();
    let title = variable("TODAI_TEST_NOTION_DATABASE");
    let database = real_database(&notion, &secrets, &id, &title).await;
    let all = notion
        .fetch_chantiers(&secrets, &id, &database, None, |_| {})
        .await
        .unwrap()
        .unwrap();

    // The first ones imported, as last edited never, and the others to suggest
    let mut db = workspace();
    setup::save(&db, Some(&database), NOW).unwrap();
    let picked = all.pages.iter().take(20).cloned().map(|mut page| {
        page.title = "Before".into();
        (page, None)
    });
    let mut import = import_of(picked.collect());
    import.data_source_id = database.data_source_id.clone();
    import.filters.status_ids.clear();
    import.suggests = true;
    chantiers::import_pages(&mut db, &import, NOW).unwrap();
    let s = setup(db);

    let now = Timestamp::now();
    let start = Instant::now();
    let outcome = refresh(&s.state, &notion, &secrets, false, now)
        .await
        .unwrap();
    println!("Full check in {:?}", start.elapsed());
    assert_eq!(outcome, read());
    let renamed = |s: &Setup| {
        let rows = rows(&s.state.db().unwrap());
        rows.iter().filter(|row| row.name != "Before").count()
    };
    println!(
        "{} of 20 renamed, {} suggested",
        renamed(&s),
        suggested(&s).len()
    );
    assert!(renamed(&s) > 0);
    assert_eq!(suggested(&s).len(), all.pages.len() - 20);

    let start = Instant::now();
    let later = now.checked_add(SignedDuration::from_mins(6)).unwrap();
    let outcome = refresh(&s.state, &notion, &secrets, false, later)
        .await
        .unwrap();
    println!("Quick check in {:?}", start.elapsed());
    assert_eq!(outcome, read());

    // Its tickets, as their links tell
    let page_ref = |id: &str| NotionRef { id: id.into() };
    let related = |results: Vec<ItemResult>| {
        results
            .into_iter()
            .flat_map(|result| match result {
                ItemResult::Found(item) => match item.snapshot {
                    LinkSnapshot::NotionPage(page) => page.related_page_ids,
                    _ => Vec::new(),
                },
                _ => Vec::new(),
            })
            .collect::<Vec<_>>()
    };
    let with_tickets = all.pages.iter().find(|page| page.ticket_count > Some(0));
    let chantier = with_tickets
        .expect("a chantier with tickets")
        .page_id
        .as_str();
    let of_it = [page_ref(chantier)];
    let results = notion
        .fetch_items(&secrets, &id, &of_it, None)
        .await
        .unwrap();
    let of_chantier = related(results);
    let tickets: Vec<_> = of_chantier.iter().take(12).map(|id| page_ref(id)).collect();
    let results = notion
        .fetch_items(&secrets, &id, &tickets, None)
        .await
        .unwrap();
    let back = results
        .into_iter()
        .filter(|result| {
            related(vec![result.clone()])
                .iter()
                .any(|id| id == chantier)
        })
        .count();
    println!(
        "{back} of {} related pages are of the chantier",
        tickets.len()
    );
    assert!(back > 0);
}
