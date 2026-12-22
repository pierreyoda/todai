use std::path::PathBuf;

use serde_json::{json, Value};

use super::*;
use crate::{
    database::{self, open_test_database, WORKSPACE},
    models::integrations::NotionAccount,
    notion::chantiers::{
        parse_chantier,
        tests::{database, page_json, schema_json, SOURCE},
    },
    secrets::FakeSecrets,
    testing::{ok, FakeServer, Response},
    workspaces,
};

pub(in crate::commands) const NOW: i64 = 1_800_000_000;
const EDITED: &str = "2026-12-20T10:12:00Z";
const OTHER_SOURCE: &str = "0b7c1f7a-2f0e-4a57-9d6c-3f1f0c5a9e99";

/// The page whose ID ends with `n`.
pub(in crate::commands) fn raw_page(n: u32, title: &str) -> Value {
    let mut page = page_json(&format!("0b7c1f7a-2f0e-4a57-9d6c-3f1f{n:08x}"));
    page["properties"]["Name"]["title"] = json!([{ "plain_text": title }]);
    page
}

pub(in crate::commands) fn page(n: u32, title: &str) -> ChantierPage {
    parse_chantier(&database(), &raw_page(n, title)).unwrap()
}

pub(in crate::commands) fn finished(mut page: ChantierPage) -> ChantierPage {
    let status = page.status.as_mut().unwrap();
    status.id = "f0c1".into();
    status.name = "Delivered".into();
    page
}

/// A workspace whose chantiers come from `database()`.
pub(in crate::commands) fn workspace() -> Connection {
    let mut db = open_test_database(&WORKSPACE);
    set_database(&mut db, database(), NOW).unwrap();
    db
}

pub(in crate::commands) fn import_of(picked: Vec<(ChantierPage, Option<&str>)>) -> ChantiersImport {
    ChantiersImport {
        data_source_id: SOURCE.to_string().try_into().unwrap(),
        picked: picked
            .into_iter()
            .map(|(page, link_to)| PickedPage {
                page,
                link_to: link_to.map(String::from),
            })
            .collect(),
        seen: Vec::new(),
        filters: ChantierFilters::default(),
        suggests: true,
    }
}

pub(in crate::commands) fn import(
    db: &mut Connection,
    picked: Vec<(ChantierPage, Option<&str>)>,
) -> Result<usize> {
    import_pages(db, &import_of(picked), NOW)
}

pub(in crate::commands) fn insert_chantier(db: &Connection, id: &str, name: &str) {
    db.execute(
        "INSERT INTO chantiers (id, name, description, color, created_at, updated_at, updated_by)
         VALUES (?1, ?2, 'Notes', 1, 5, 5, 'octocat')",
        [id, name],
    )
    .unwrap();
}

#[derive(Debug, PartialEq)]
pub(in crate::commands) struct Row {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: u32,
    pub completed_at: Option<i64>,
    pub page_id: Option<String>,
    pub deleted: bool,
    pub updated: (i64, Option<String>),
}

pub(in crate::commands) fn rows(db: &Connection) -> Vec<Row> {
    let mut statement = db
        .prepare("SELECT * FROM chantiers ORDER BY name, id")
        .unwrap();
    let rows = statement.query_map([], |row| {
        Ok(Row {
            id: row.get("id")?,
            name: row.get("name")?,
            description: row.get("description")?,
            color: row.get("color")?,
            completed_at: row.get("completed_at")?,
            page_id: row.get("notion_page_id")?,
            deleted: row.get::<_, Option<i64>>("deleted_at")?.is_some(),
            updated: (row.get("updated_at")?, row.get("updated_by")?),
        })
    });
    rows.unwrap().map(|row| row.unwrap()).collect()
}

pub(in crate::commands) fn count(db: &Connection, table: &str) -> i64 {
    db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
        row.get(0)
    })
    .unwrap()
}

pub(in crate::commands) fn seconds(time: &str) -> i64 {
    time.parse::<Timestamp>().unwrap().as_second()
}

#[test]
fn an_import_creates_chantiers_with_their_name_color_and_completion() {
    let mut db = workspace();
    let mut plain = page(2, "  ");
    plain.types.clear();
    plain.status = None;
    let picked = vec![
        (page(1, " Export "), None),
        (plain, None),
        (finished(page(3, "Reports")), None),
    ];
    assert_eq!(import(&mut db, picked).unwrap(), 3);

    let rows = rows(&db);
    let facts: Vec<_> = rows
        .iter()
        .map(|row| (&*row.name, row.color, row.completed_at))
        .collect();
    assert_eq!(
        facts,
        [
            ("Export", 0xF76B15, None),
            ("Reports", 0xF76B15, Some(seconds(EDITED))),
            ("Untitled", 0x5B7083, None),
        ]
    );
    let first = page(1, "");
    assert_eq!(rows[0].page_id.as_deref(), Some(first.page_id.as_str()));
    assert_eq!(rows[0].updated, (NOW, None));
    // The one that a teammate gets too
    let id = ItemId::of_notion_page(&first.page_id, first.created_at).unwrap();
    assert_eq!(rows[0].id, id.as_str());

    let snapshot: String = db
        .query_row(
            "SELECT snapshot FROM chantier_pages WHERE page_id = ?1",
            [first.page_id.as_str()],
            |row| row.get(0),
        )
        .unwrap();
    let snapshot: ChantierPage = serde_json::from_str(&snapshot).unwrap();
    assert_eq!(snapshot, page(1, " Export "));
}

#[test]
fn a_page_already_imported_is_left_as_it_is() {
    let mut db = workspace();
    import(&mut db, vec![(page(1, "Export"), None)]).unwrap();
    let before = rows(&db);
    let again = vec![(page(1, "Other"), None), (page(1, "Other"), None)];
    assert_eq!(import(&mut db, again).unwrap(), 0);
    assert_eq!(rows(&db), before);
}

#[test]
fn linking_a_chantier_keeps_its_color_and_its_notes() {
    let mut db = workspace();
    insert_chantier(&db, "a", "export");
    let picked = vec![(finished(page(1, "Export")), Some("a"))];
    assert_eq!(import(&mut db, picked).unwrap(), 1);
    assert_eq!(
        rows(&db),
        [Row {
            id: "a".into(),
            name: "Export".into(),
            description: Some("Notes".into()),
            color: 1,
            completed_at: Some(seconds(EDITED)),
            page_id: Some(page(1, "").page_id.as_str().into()),
            deleted: false,
            updated: (NOW, None),
        }]
    );
}

#[test]
fn the_status_of_a_page_decides_of_the_completion_of_a_linked_chantier() {
    let mut without = page(3, "C");
    without.status = None;
    for (picked, completed_at) in [
        (page(1, "A"), None),
        (finished(page(2, "B")), Some(7)),
        // Not known: as it is
        (without, Some(7)),
    ] {
        let mut db = workspace();
        insert_chantier(&db, "a", "A");
        db.execute("UPDATE chantiers SET completed_at = 7", [])
            .unwrap();
        import(&mut db, vec![(picked, Some("a"))]).unwrap();
        assert_eq!(rows(&db)[0].completed_at, completed_at);
    }
}

#[test]
fn an_import_that_fails_imports_nothing() {
    let mut db = workspace();
    insert_chantier(&db, "linked", "Linked");
    import(&mut db, vec![(page(1, "Linked"), Some("linked"))]).unwrap();
    insert_chantier(&db, "deleted", "Deleted");
    db.execute(
        "UPDATE chantiers SET deleted_at = 1 WHERE id = 'deleted'",
        [],
    )
    .unwrap();
    insert_chantier(&db, "free", "Free");
    let before = rows(&db);
    for refused in [
        // To another page, deleted, unknown, then a page of another chantier
        (page(3, "B"), Some("linked")),
        (page(3, "B"), Some("deleted")),
        (page(3, "B"), Some("unknown")),
        (page(1, "B"), Some("free")),
    ] {
        let result = import(&mut db, vec![(page(2, "A"), None), refused]);
        assert!(result.is_err());
        assert_eq!(rows(&db), before);
        assert_eq!(count(&db, "chantier_pages"), 1);
    }
}

#[test]
fn importing_a_deleted_chantier_again_restores_it() {
    let mut db = workspace();
    import(&mut db, vec![(page(1, "Export"), None)]).unwrap();
    db.execute(
        "UPDATE chantiers SET description = 'Notes', color = 3, deleted_at = 9",
        [],
    )
    .unwrap();
    let id = rows(&db)[0].id.clone();
    // Deleted after it was linked to the same page, but created later
    insert_chantier(&db, "later", "Later");
    db.execute(
        "UPDATE chantiers SET notion_page_id = ?1, created_at = ?2, deleted_at = 9 WHERE id = 'later'",
        (page(1, "").page_id.as_str(), NOW + 1),
    )
    .unwrap();

    assert_eq!(
        import(&mut db, vec![(page(1, "Exports"), None)]).unwrap(),
        1
    );
    let rows = rows(&db);
    let restored = rows.iter().find(|row| !row.deleted).unwrap();
    assert_eq!((&restored.id, &*restored.name), (&id, "Exports"));
    assert_eq!(
        (restored.description.as_deref(), restored.color),
        (Some("Notes"), 3)
    );
    assert_eq!(rows.iter().filter(|row| row.deleted).count(), 1);
}

#[test]
fn a_page_can_be_imported_again_once_its_chantier_was_unlinked() {
    let mut db = workspace();
    import(&mut db, vec![(page(1, "Export"), None)]).unwrap();
    stop_database(&mut db, NOW).unwrap();
    set_database(&mut db, database(), NOW).unwrap();
    // The unlinked one is kept, so the new one needs another ID
    assert_eq!(import(&mut db, vec![(page(1, "Export"), None)]).unwrap(), 1);
    assert_eq!(
        rows(&db).iter().filter(|row| row.page_id.is_some()).count(),
        1
    );
    assert_eq!(rows(&db).len(), 2);

    // Unlinked, then deleted: restored
    stop_database(&mut db, NOW).unwrap();
    set_database(&mut db, database(), NOW).unwrap();
    db.execute("UPDATE chantiers SET deleted_at = 9", [])
        .unwrap();
    assert_eq!(import(&mut db, vec![(page(1, "Export"), None)]).unwrap(), 1);
    assert_eq!(rows(&db).len(), 2);
}

#[test]
fn an_import_remembers_the_filters_and_the_pages_seen() {
    let mut db = workspace();
    let setup = database_setup(&db).unwrap().unwrap();
    assert_eq!((setup.filters, setup.suggests), (None, true));

    let filters = ChantierFilters {
        status_ids: vec![Some("w2".into()), None],
        type_id: None,
        lead_id: Some("u1".into()),
    };
    let mut import = import_of(vec![(page(1, "Export"), None)]);
    import.seen = vec![page(1, "").page_id, page(2, "").page_id];
    import.filters = filters.clone();
    import.suggests = false;
    for _ in 0..2 {
        import_pages(&mut db, &import, NOW).unwrap();
    }
    let setup = database_setup(&db).unwrap().unwrap();
    assert_eq!((setup.filters, setup.suggests), (Some(filters), false));
    assert_eq!(count(&db, "notion_seen_pages"), 2);
}

#[test]
fn a_setup_without_a_finished_status_is_refused() {
    let mut db = open_test_database(&WORKSPACE);
    let mut setup = database();
    setup.finished_options.clear();
    assert!(set_database(&mut db, setup, NOW).is_err());
    assert_eq!(database_setup(&db).unwrap(), None);
}

#[test]
fn saving_the_same_setup_changes_nothing() {
    let mut db = workspace();
    set_database(&mut db, database(), NOW + 1).unwrap();
    let updated_at = |db: &Connection| -> i64 {
        db.query_row("SELECT updated_at FROM notion_database", [], |row| {
            row.get(0)
        })
        .unwrap()
    };
    assert_eq!(updated_at(&db), NOW);
    let mut renamed = database();
    renamed.title = "Projects".into();
    set_database(&mut db, renamed, NOW + 2).unwrap();
    assert_eq!(updated_at(&db), NOW + 2);
}

#[test]
fn only_another_database_or_none_unlinks_the_chantiers() {
    let mut other = database();
    other.data_source_id = OTHER_SOURCE.to_string().try_into().unwrap();
    let mut columns = database();
    columns.lead_column = None;
    for (setup, still_linked) in [(Some(columns), true), (Some(other), false), (None, false)] {
        let mut db = workspace();
        let pages = vec![(page(1, "A"), None), (page(2, "B"), None)];
        import(&mut db, pages).unwrap();
        db.execute("UPDATE chantiers SET deleted_at = 9 WHERE name = 'B'", [])
            .unwrap();
        match setup {
            Some(setup) => set_database(&mut db, setup, NOW + 1).unwrap(),
            None => stop_database(&mut db, NOW + 1).unwrap(),
        }
        let rows = rows(&db);
        assert_eq!(
            (&*rows[0].name, rows[0].page_id.is_some()),
            ("A", still_linked)
        );
        // A deleted one keeps it, to be restored
        assert!(rows[1].page_id.is_some());
    }
}

#[test]
fn an_import_of_a_database_not_used_anymore_is_refused() {
    let mut db = workspace();
    stop_database(&mut db, NOW).unwrap();
    assert!(import(&mut db, vec![(page(1, "A"), None)]).is_err());
}

#[test]
fn ticket_links_are_done_as_the_chantiers_of_their_database() {
    use crate::notion::{
        rules::{DoneOption, NotionDoneRule},
        snapshot::ColumnKind,
    };
    let mut db = open_test_database(&WORKSPACE);
    let rule = NotionDoneRule {
        data_source_id: SOURCE.into(),
        database_title: "Chantiers".into(),
        property_id: "other".into(),
        property_name: "Other".into(),
        property_kind: ColumnKind::Select,
        done_options: vec![DoneOption {
            id: "x".into(),
            name: "X".into(),
        }],
        updated_at: None,
        of_chantiers: false,
    };
    rules::set(&db, &rule, NOW).unwrap();
    set_database(&mut db, database(), NOW).unwrap();
    let listed = rules::list(&db).unwrap();
    assert_eq!(listed.len(), 1);
    assert!(listed[0].of_chantiers);
    assert_eq!(listed[0].property_id, "aB%3Fz");
    assert_eq!(listed[0].done_options[0].id, "f0c1");
    // It's changed in the setup of the chantiers only
    assert!(rules::set(&db, &rule, NOW).is_err());

    // The one that the user had set is back
    stop_database(&mut db, NOW).unwrap();
    assert_eq!(rules::list(&db).unwrap()[0].property_id, "other");
}

pub(in crate::commands) struct Setup {
    pub dir: tempfile::TempDir,
    pub state: AppState,
    pub workspace_id: String,
    pub secrets: FakeSecrets,
}

/// An open workspace, connected to Notion.
pub(in crate::commands) fn setup(db: Connection) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let app_db = open_test_database(&database::APP);
    let path = dir.path().join("work.sqlite3");
    let (work, _) = workspaces::create(&app_db, "Work", &path, NOW).unwrap();
    workspaces::set_active(&app_db, &work.id, NOW).unwrap();
    let account = NotionAccount {
        user_id: "u1".into(),
        name: Some("Mona".into()),
        email: None,
        workspace_name: None,
    };
    workspaces::set_notion_account(&app_db, &work.id, Some(&account)).unwrap();
    Setup {
        dir,
        state: AppState::new(app_db, Some(db), PathBuf::from("backups")),
        secrets: FakeSecrets::with(&work.id, "ntn_t"),
        workspace_id: work.id,
    }
}

/// Whether each page of the import window already has a chantier.
pub(in crate::commands) async fn list_imported(s: &Setup, notion: &Notion) -> Vec<bool> {
    let found = list(&s.state, notion, &s.secrets, |_| {}).await.unwrap();
    found.pages.iter().map(|page| page.is_imported).collect()
}

pub(in crate::commands) fn group(pages: Vec<Value>) -> Response {
    ok(json!({ "results": pages, "has_more": false, "next_cursor": null }).to_string())
}

#[tokio::test]
async fn lists_the_pages_with_what_todai_has_of_them() {
    let mut db = workspace();
    import(&mut db, vec![(page(1, "Imported"), None)]).unwrap();
    insert_chantier(&db, "a", " EXPORT");
    insert_chantier(&db, "gone", "Gone");
    db.execute("UPDATE chantiers SET deleted_at = 1 WHERE id = 'gone'", [])
        .unwrap();
    let s = setup(db);
    let server = FakeServer::serve(vec![
        ok(schema_json().to_string()),
        group(vec![
            raw_page(1, "Imported"),
            raw_page(2, "Export "),
            raw_page(3, "Export"),
            raw_page(4, "Gone"),
        ]),
    ]);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let read = std::sync::Mutex::new(Vec::new());
    let found = list(&s.state, &notion, &s.secrets, |count| {
        read.lock().unwrap().push(count);
    })
    .await
    .unwrap();
    assert_eq!(*read.lock().unwrap(), [4]);
    assert!(found.is_complete);
    let statuses = found.statuses.unwrap();
    assert_eq!(statuses.len(), 3);
    let facts: Vec<_> = found
        .pages
        .iter()
        .map(|page| (page.is_imported, page.same_name.as_ref().map(|it| &*it.id)))
        .collect();
    // A chantier is suggested for one page only
    assert_eq!(
        facts,
        [
            (true, None),
            (false, Some("a")),
            (false, None),
            (false, None)
        ]
    );
}

#[tokio::test]
async fn tells_that_the_status_column_is_gone() {
    let s = setup(workspace());
    let mut schema = schema_json();
    schema["properties"]
        .as_object_mut()
        .unwrap()
        .remove("Status");
    let server = FakeServer::serve(vec![ok(schema.to_string()), group(vec![])]);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let found = list(&s.state, &notion, &s.secrets, |_| {}).await.unwrap();
    assert_eq!(found.statuses, None);
}

#[tokio::test]
async fn needs_a_database_and_a_connection() {
    let s = setup(open_test_database(&WORKSPACE));
    let server = FakeServer::serve(Vec::new());
    let notion = Notion::with_endpoint(&server.url).unwrap();
    assert!(list(&s.state, &notion, &s.secrets, |_| {}).await.is_err());
    workspaces::set_notion_account(&s.state.app_db(), &s.workspace_id, None).unwrap();
    assert!(find(&s.state, &notion, &s.secrets, "").await.is_err());
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn a_refused_token_needs_the_user() {
    let s = setup(workspace());
    let refusal = || (401, Vec::new(), r#"{"code":"unauthorized"}"#.to_string());
    let server = FakeServer::serve(vec![refusal(), refusal()]);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    assert!(list(&s.state, &notion, &s.secrets, |_| {}).await.is_err());
    assert_eq!(
        s.state.attention(Provider::Notion, &s.workspace_id),
        Some(IntegrationProblem::TokenRefused)
    );
}

#[tokio::test]
async fn finds_databases_by_title_or_by_address() {
    let s = setup(open_test_database(&WORKSPACE));
    let at_address = json!({
        "object": "database", "id": "0b7c1f7a-2f0e-4a57-9d6c-3f1f0c5a9e33",
        "data_sources": [{ "id": SOURCE, "name": "Chantiers" }],
    });
    let missing = (
        404,
        Vec::new(),
        r#"{"code":"object_not_found"}"#.to_string(),
    );
    let server = FakeServer::serve(vec![
        group(vec![schema_json()]),
        ok(at_address.to_string()),
        missing.clone(),
        missing,
    ]);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let address = "https://www.notion.so/acme/0b7c1f7a2f0e4a579d6c3f1f0c5a9e33?v=8c1d2e3f4a5b46c7d8e9f0a1b2c3d4e5";
    for (text, count) in [("chantiers", 1), (address, 1), (address, 0)] {
        let found = find(&s.state, &notion, &s.secrets, text).await.unwrap();
        assert_eq!(found.databases.len(), count, "{text}");
        for database in found.databases {
            assert_eq!(database.data_source_id.as_str(), SOURCE);
            assert_eq!(database.title, "Chantiers");
        }
    }
    let paths: Vec<String> = server.requests().into_iter().map(|it| it.path).collect();
    let database = "/databases/0b7c1f7a2f0e4a579d6c3f1f0c5a9e33";
    let page = "/pages/0b7c1f7a2f0e4a579d6c3f1f0c5a9e33";
    assert_eq!(paths, ["/search", database, database, page]);
}

#[tokio::test]
async fn finds_the_database_of_the_page_at_an_address() {
    let s = setup(open_test_database(&WORKSPACE));
    let not_a_database = (
        400,
        Vec::new(),
        r#"{"code":"validation_error","message":"It is a page, not a database."}"#.to_string(),
    );
    let mut elsewhere = raw_page(2, "Not in a database");
    elsewhere["parent"] = json!({ "type": "page_id", "page_id": SOURCE });
    let server = FakeServer::serve(vec![
        not_a_database.clone(),
        alone(&raw_page(1, "Export")),
        ok(schema_json().to_string()),
        not_a_database,
        alone(&elsewhere),
    ]);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let address =
        |n: u32| format!("https://app.notion.com/p/Export-0b7c1f7a2f0e4a579d6c3f1f{n:08x}?pvs=204");
    let found = find(&s.state, &notion, &s.secrets, &address(1))
        .await
        .unwrap();
    let ids: Vec<_> = found
        .databases
        .iter()
        .map(|it| (it.data_source_id.as_str(), &*it.title))
        .collect();
    assert_eq!(ids, [(SOURCE, "Chantiers")]);
    let found = find(&s.state, &notion, &s.secrets, &address(2))
        .await
        .unwrap();
    assert!(found.databases.is_empty());
}

#[tokio::test]
async fn suggests_the_columns_of_a_database_then_its_setup() {
    let s = setup(open_test_database(&WORKSPACE));
    let server = FakeServer::serve(vec![
        ok(schema_json().to_string()),
        ok(schema_json().to_string()),
    ]);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let source: DataSourceId = SOURCE.to_string().try_into().unwrap();
    let found = columns(&s.state, &notion, &s.secrets, &source)
        .await
        .unwrap();
    assert!(found.status[0].suggested_finished.is_empty());
    assert_eq!(found.suggested.lead.as_deref(), Some("le"));

    let mut picked = database();
    picked.lead_column = None;
    set_database(&mut s.state.db().unwrap(), picked, NOW).unwrap();
    let found = columns(&s.state, &notion, &s.secrets, &source)
        .await
        .unwrap();
    assert_eq!(found.status[0].suggested_finished, ["f0c1"]);
    assert_eq!(found.suggested.lead, None);
}

fn alone(page: &Value) -> Response {
    ok(page.to_string())
}

#[tokio::test]
async fn links_a_chantier_to_the_page_at_an_address() {
    let db = workspace();
    insert_chantier(&db, "a", "Mine");
    let s = setup(db);
    let mut page = raw_page(1, "Export");
    page["properties"]["Status"]["select"]["id"] = json!("f0c1");
    let server = FakeServer::serve(vec![alone(&page)]);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let url = "https://www.notion.so/acme/Export-0b7c1f7a2f0e4a579d6c3f1f00000001?pvs=4";
    link(&s.state, &notion, &s.secrets, "a".into(), url)
        .await
        .unwrap();
    assert_eq!(
        server.requests()[0].path,
        "/pages/0b7c1f7a2f0e4a579d6c3f1f00000001"
    );
    {
        let db = s.state.db().unwrap();
        let row = rows(&db).remove(0);
        assert_eq!((&*row.id, &*row.name, row.color), ("a", "Export", 1));
        assert_eq!(row.description.as_deref(), Some("Notes"));
        assert!(row.completed_at.is_some() && row.page_id.is_some());
        assert_eq!(count(&db, "chantier_pages"), 1);
    }

    // Unlinked: the same, but for the user to change
    let mut db = s.state.db().unwrap();
    unlink(&mut db, "a", NOW).unwrap();
    unlink(&mut db, "a", NOW).unwrap();
    let row = rows(&db).remove(0);
    assert_eq!((&*row.name, row.page_id), ("Export", None));
    assert!(row.completed_at.is_some());
    assert_eq!(row.updated, (NOW, None));
    // And not suggested
    assert_eq!(count(&db, "notion_seen_pages"), 1);
    assert!(unlink(&mut db, "unknown", NOW).is_err());
}

#[tokio::test]
async fn refuses_to_link_a_page_that_cant_be() {
    let mut db = workspace();
    import(&mut db, vec![(page(1, "Taken"), None)]).unwrap();
    insert_chantier(&db, "a", "Mine");
    let s = setup(db);
    let mut elsewhere = raw_page(2, "Export");
    elsewhere["parent"]["data_source_id"] = json!(OTHER_SOURCE);
    let mut in_trash = raw_page(2, "Export");
    in_trash["in_trash"] = json!(true);
    let missing = (
        404,
        Vec::new(),
        r#"{"code":"object_not_found"}"#.to_string(),
    );
    let address = |n: u32| format!("https://www.notion.so/0b7c1f7a2f0e4a579d6c3f1f{n:08x}");
    let cases = [
        ("https://example.com".to_string(), None, "address"),
        (
            address(1),
            Some(alone(&raw_page(1, "Taken"))),
            r#"already linked to the chantier "Taken""#,
        ),
        (
            address(2),
            Some(alone(&elsewhere)),
            r#"isn't in the Notion database "Chantiers""#,
        ),
        (address(2), Some(alone(&in_trash)), "trash"),
        (address(2), Some(missing), "can't read this page"),
    ];
    for (url, response, reason) in cases {
        let server = FakeServer::serve(response.into_iter().collect());
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let error = link(&s.state, &notion, &s.secrets, "a".into(), &url)
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains(reason), "{error}");
    }
    let rows = rows(&s.state.db().unwrap());
    assert_eq!(rows.iter().filter(|row| row.page_id.is_some()).count(), 1);
}
