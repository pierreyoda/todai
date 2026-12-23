use rusqlite::params;
use serde_json::json;

use super::*;
use crate::{
    database,
    github::{
        fake::{FakeGitHub, BRANCH, FOLDER, NAME, NOT_A_COLLABORATOR, OWNER, STRANGER, USER_ID},
        repository::Location,
        testing::FakeTokens,
    },
    team::{summary::ItemChange, sync::ChangeState},
};

const NOW: i64 = 1_800_000_000;
const COPY: &str = "copy";

/// A computer whose active workspace, "Mine", is connected to GitHub, and has two tickets.
struct Computer {
    dir: tempfile::TempDir,
    state: AppState,
    mine: String,
    client: GitHub,
}

fn located(folder: &str) -> TeamLocation {
    TeamLocation::GitHub(Location::new(OWNER, NAME, BRANCH, folder).unwrap())
}

impl Computer {
    fn new(github: &FakeGitHub, login: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let app_db = database::open_test_database(&database::APP);
        let path = dir.path().join("mine.sqlite3");
        let (mine, db) = workspaces::create(&app_db, "Mine", &path, NOW).unwrap();
        workspaces::set_active(&app_db, &mine.id, NOW).unwrap();
        workspaces::set_github_login(&app_db, &mine.id, Some(login)).unwrap();
        for title in ["One", "Two"] {
            db.execute(
                "INSERT INTO tickets (id, title, position, created_at, updated_at) VALUES (?1, ?2, '80', ?3, ?3)",
                params![Uuid::now_v7().to_string(), title, NOW],
            )
            .unwrap();
        }
        let state = AppState::new(app_db, Some(db), dir.path().join("backups"));
        Self {
            dir,
            state,
            mine: mine.id,
            client: github.client(),
        }
    }

    async fn create(&self, mode: PublishMode) -> Result<TeamCreation> {
        let tokens = self.tokens();
        create(
            &self.state,
            &tokens,
            &self.client,
            " Core ",
            located(FOLDER),
            mode,
        )
        .await
    }

    /// The account of the active workspace.
    fn login(&self) -> String {
        connected_workspace(&self.state).map_or_else(|_| "none".into(), |(_, login)| login)
    }

    fn tokens(&self) -> FakeTokens {
        FakeTokens::of(&self.login())
    }

    fn joined_path(&self) -> PathBuf {
        self.dir.path().join("joined.sqlite3")
    }

    async fn join(&self) -> Result<Workspace> {
        let (tokens, path) = (self.tokens(), self.joined_path());
        join(
            &self.state,
            &tokens,
            &self.client,
            "Joined",
            &path,
            located(FOLDER),
        )
        .await
    }

    async fn move_to(&self, folder: &str) -> Result<Option<String>> {
        move_to(&self.state, &self.tokens(), &self.client, located(folder)).await
    }

    async fn confirm(&self) -> Result<Option<String>> {
        confirm_account(&self.state, &self.tokens(), &self.client).await
    }

    async fn check(&self, repository: &str, branch: Option<&str>) -> Result<TeamRepository> {
        let (tokens, branch) = (self.tokens(), branch.map(String::from));
        check_repository(&self.state, &tokens, &self.client, repository, branch).await
    }

    /// Pushes everything.
    async fn push(&self, mode: PublishMode) -> PushOutcome {
        let merge = mode == PublishMode::Merge;
        push(&self.state, &self.tokens(), &self.client, merge, Vec::new())
            .await
            .unwrap()
    }

    async fn ask(&self, reviewers: &[&str]) -> PushOutcome {
        let reviewers = reviewers.iter().map(ToString::to_string).collect();
        push(&self.state, &self.tokens(), &self.client, false, reviewers)
            .await
            .unwrap()
    }

    async fn pull(&self) -> PullOutcome {
        pull(&self.state, &self.tokens(), &self.client)
            .await
            .unwrap()
    }

    fn status(&self) -> SyncStatus {
        status(&self.state).unwrap().unwrap()
    }

    /// What a push would publish, its first change aside: the user's member file.
    fn preview(&self) -> Vec<(String, ItemChange, ChangeState)> {
        let link = current_link(&self.state).unwrap();
        let changes = sync::preview(&self.state, &link).unwrap().into_iter();
        let items = changes.filter(|change| change.summary.kind == "ticket");
        items
            .map(|change| (change.summary.name, change.summary.change, change.state))
            .collect()
    }

    fn change(&self, sql: &str) {
        self.state.db().unwrap().execute_batch(sql).unwrap();
    }

    fn connect(&self, login: Option<&str>) {
        workspaces::set_github_login(&self.state.app_db(), &self.mine, login).unwrap();
    }

    fn rename_all(&self, title: &str) {
        let db = self.state.db().unwrap();
        db.execute("UPDATE tickets SET title = ?1, updated_by = NULL", [title])
            .unwrap();
    }

    fn titles(&self) -> Vec<String> {
        let db = self.state.db().unwrap();
        let mut statement = db.prepare("SELECT title FROM tickets ORDER BY id").unwrap();
        let titles = statement.query_map([], |row| row.get(0)).unwrap();
        titles.map(|title| title.unwrap()).collect()
    }

    fn team(&self) -> Option<Team> {
        team(&self.state).unwrap()
    }

    fn members(&self) -> Vec<String> {
        let members = members(&self.state).unwrap().into_iter();
        members.map(|member| member.login.to_string()).collect()
    }
}

/// The files of the team folder, by their path in it.
fn shared(github: &FakeGitHub, folder: &str) -> Vec<String> {
    let files = github.files(BRANCH).into_keys();
    let prefix = format!("{folder}/");
    files
        .filter_map(|path| path.strip_prefix(&prefix).map(String::from))
        .collect()
}

/// Copies the team folder, as when moving it to another repository.
fn copy(github: &FakeGitHub) {
    for (path, content) in github.files(BRANCH) {
        if let Some(path) = path.strip_prefix(&format!("{FOLDER}/")) {
            github.commit(&format!("{COPY}/{path}"), Some(content.as_bytes()));
        }
    }
}

#[tokio::test]
async fn creating_a_team_shares_no_ticket_before_the_first_push() {
    let github = FakeGitHub::new();
    let mona = Computer::new(&github, "Octocat");
    let scope = {
        let db = mona.state.db().unwrap();
        // A dismissed chantier is never shared
        db.execute_batch(
            "INSERT INTO chantiers (id, name, from_sprint, dismissed_at, color, created_at, updated_at)
             VALUES ('0194a0c0-0000-7000-8000-0000000000c1', 'Kept', 1, NULL, 0, 0, 0),
                 ('0194a0c0-0000-7000-8000-0000000000c2', 'Dismissed', 1, 5, 0, 0, 0)",
        )
        .unwrap();
        let scope = shared_scope(&db).unwrap();
        db.execute("UPDATE chantiers SET dismissed_at = 5", [])
            .unwrap();
        scope
    };
    assert_eq!((scope.tickets, scope.chantiers, scope.tags), (2, 1, 0));
    assert_eq!((mona.team(), mona.members()), (None, Vec::new()));

    let created = mona.create(PublishMode::Merge).await.unwrap();
    assert_eq!((created.url, created.refusal), (None, None));
    assert_eq!(
        shared(&github, FOLDER),
        ["members/octocat.json", "team.json"]
    );
    let member = &github.files(BRANCH)[&format!("{FOLDER}/members/octocat.json")];
    assert!(member.contains(&USER_ID.to_string()) && member.contains("Mona"));
    let team = mona.team().unwrap();
    assert_eq!((team.name.as_str(), team.creation_url), ("Core", None));
    assert_eq!(
        (team.login.as_str(), team.location),
        ("octocat", located(FOLDER))
    );
    assert_eq!(mona.members(), ["octocat"]);

    assert_eq!(
        mona.push(PublishMode::Merge).await,
        PushOutcome::Merged { files: 2 }
    );
    assert_eq!(shared(&github, FOLDER).len(), 4);

    // Only one team per workspace
    assert!(mona.create(PublishMode::Merge).await.is_err());
}

#[tokio::test]
async fn nobody_joins_a_team_whose_pull_request_is_open() {
    let github = FakeGitHub::new();
    let (mona, hubot) = (
        Computer::new(&github, "octocat"),
        Computer::new(&github, "hubot"),
    );
    let url = mona.create(PublishMode::Propose).await.unwrap().url;
    assert_eq!(
        url.as_deref(),
        Some("https://github.com/acme/tickets/pull/1")
    );
    assert_eq!(mona.team().unwrap().creation_url, url);
    assert_eq!(github.pulls().len(), 1);

    let error = hubot.join().await.unwrap_err().to_string();
    assert!(error.contains("contains no team yet"), "{error}");
    assert!(!hubot.joined_path().exists());
    assert_eq!(workspaces::list(&hubot.state.app_db()).unwrap().len(), 1);

    github.accept_all();
    hubot.join().await.unwrap();
}

#[tokio::test]
async fn joining_a_team_pulls_it_into_a_new_workspace() {
    let github = FakeGitHub::new();
    let (mona, hubot) = (
        Computer::new(&github, "octocat"),
        Computer::new(&github, "hubot"),
    );
    mona.create(PublishMode::Merge).await.unwrap();
    mona.push(PublishMode::Merge).await;
    hubot.rename_all("Private");

    let joined = hubot.join().await.unwrap();
    assert!(joined.is_active && joined.available);
    assert_eq!(
        (joined.name.as_str(), joined.github_login.as_deref()),
        ("Joined", Some("hubot"))
    );
    assert_eq!(hubot.titles(), ["One", "Two"]);
    assert_eq!(hubot.members(), ["hubot", "octocat"]);
    assert_eq!(hubot.team().unwrap().name, "Core");
    assert!(!shared(&github, FOLDER).contains(&"members/hubot.json".into()));
    assert_eq!(
        hubot.push(PublishMode::Merge).await,
        PushOutcome::Merged { files: 1 }
    );
    assert!(shared(&github, FOLDER).contains(&"members/hubot.json".into()));

    // The other workspace is still local
    assert!(links::find(&hubot.state.app_db(), &hubot.mine)
        .unwrap()
        .is_none());
    assert_eq!(
        github
            .files(BRANCH)
            .values()
            .filter(|file| file.contains("Private"))
            .count(),
        0
    );

    // The file is taken: nothing changes
    assert!(hubot.join().await.is_err());
    assert!(hubot.joined_path().exists());
    assert_eq!(workspaces::list(&hubot.state.app_db()).unwrap().len(), 2);
}

#[tokio::test]
async fn a_link_is_only_created_where_a_team_can_be() {
    let github = FakeGitHub::new();
    let mona = Computer::new(&github, "octocat");
    let refused = |result: Result<TeamCreation>| {
        assert_eq!(mona.team(), None);
        result.unwrap_err().to_string()
    };

    mona.connect(None);
    let error = refused(mona.create(PublishMode::Merge).await);
    assert!(
        error.starts_with("Connect this workspace to GitHub first"),
        "{error}"
    );
    assert!(github.requests().is_empty());
    mona.connect(Some("octocat"));

    github.set(|settings| settings.is_private = false);
    let error = refused(mona.create(PublishMode::Merge).await);
    assert!(error.contains("is public"), "{error}");
    github.set(|settings| {
        settings.is_private = true;
        settings.can_write = false;
    });
    let error = refused(mona.create(PublishMode::Merge).await);
    assert!(error.contains("write access is necessary"), "{error}");

    // Refused halfway: still local, to try again
    github.set(|settings| {
        settings.can_write = true;
        settings.refuses_branches = true;
    });
    refused(mona.create(PublishMode::Merge).await);
    github.set(|settings| settings.refuses_branches = false);

    let ticket = format!("{FOLDER}/members/hubot.json");
    github.commit(&ticket, Some(b"{}"));
    let error = refused(mona.create(PublishMode::Merge).await);
    assert!(error.contains("not its team.json"), "{error}");
    github.commit(&ticket, None);

    let hubot = Computer::new(&github, "hubot");
    hubot.create(PublishMode::Merge).await.unwrap();
    let error = refused(mona.create(PublishMode::Merge).await);
    assert!(error.contains("join it instead"), "{error}");
}

#[tokio::test]
async fn moving_a_team_keeps_the_local_changes() {
    let github = FakeGitHub::new();
    let mona = Computer::new(&github, "octocat");
    mona.create(PublishMode::Merge).await.unwrap();
    mona.push(PublishMode::Merge).await;
    copy(&github);
    mona.rename_all("New");
    mona.push(PublishMode::Propose).await;

    assert!(mona.move_to(FOLDER).await.is_err(), "Already there");
    assert!(mona.move_to("elsewhere").await.is_err(), "No team there");
    let left = mona.move_to(COPY).await.unwrap();
    assert_eq!(
        left.as_deref(),
        Some("https://github.com/acme/tickets/pull/3")
    );
    assert_eq!(mona.team().unwrap().location, located(COPY));
    assert_eq!(mona.titles(), ["New", "New"]);

    // Both changes again, without any conflict
    assert_eq!(
        mona.push(PublishMode::Merge).await,
        PushOutcome::Merged { files: 2 }
    );
    let count = |folder: &str| {
        let files = github.files(BRANCH).into_iter();
        files
            .filter(|(path, content)| path.starts_with(folder) && content.contains("New"))
            .count()
    };
    assert_eq!((count(COPY), count(FOLDER)), (2, 0));
}

#[tokio::test]
async fn a_team_never_moves_to_the_folder_of_another_one() {
    let github = FakeGitHub::new();
    let (mona, hubot) = (
        Computer::new(&github, "octocat"),
        Computer::new(&github, "hubot"),
    );
    mona.create(PublishMode::Merge).await.unwrap();
    let tokens = hubot.tokens();
    create(
        &hubot.state,
        &tokens,
        &hubot.client,
        "Other",
        located(COPY),
        PublishMode::Merge,
    )
    .await
    .unwrap();
    let error = mona.move_to(COPY).await.unwrap_err().to_string();
    assert!(error.contains("another team, \"Other\""), "{error}");
    assert_eq!(mona.team().unwrap().location, located(FOLDER));
}

#[tokio::test]
async fn another_account_is_only_used_once_confirmed() {
    let github = FakeGitHub::new();
    let mona = Computer::new(&github, "octocat");
    mona.create(PublishMode::Merge).await.unwrap();
    mona.push(PublishMode::Merge).await;
    assert_eq!(mona.confirm().await.unwrap(), None, "Nothing to confirm");
    mona.rename_all("New");
    mona.push(PublishMode::Propose).await;

    mona.connect(Some("Mona2"));
    let LocatedLink { link, .. } = active_link(&mona.state.app_db()).unwrap().unwrap();
    let error = sync::status(&mona.state, &link).unwrap_err();
    assert!(matches!(error, TodaiError::OtherAccount { .. }), "{error}");
    assert_eq!(mona.team().unwrap().login.as_str(), "octocat");

    let left = mona.confirm().await.unwrap();
    assert_eq!(
        left.as_deref(),
        Some("https://github.com/acme/tickets/pull/3")
    );
    assert_eq!(mona.team().unwrap().login.as_str(), "mona2");
    // The former one is still in the team
    assert_eq!(mona.members(), ["mona2", "octocat"]);
    assert_eq!(
        mona.push(PublishMode::Merge).await,
        PushOutcome::Merged { files: 3 }
    );
    assert!(shared(&github, FOLDER).contains(&"members/mona2.json".into()));
}

#[tokio::test]
async fn the_notes_of_a_confirmed_account_are_not_deleted_from_the_team() {
    let github = FakeGitHub::new();
    let mona = Computer::new(&github, "octocat");
    mona.create(PublishMode::Merge).await.unwrap();
    mona.push(PublishMode::Merge).await;
    let theirs = r#"{"author":"mona2","month":"2026-12","notes":{"2026-12-21":{"content":"Theirs",
        "createdAt":"2026-12-21T21:18:00Z","updatedAt":"2026-12-21T21:18:00Z"}}}"#;
    let path = format!("{FOLDER}/notes/mona2/2026-12.json");
    github.commit(&path, Some(theirs.as_bytes()));
    mona.pull().await;
    mona.connect(Some("Mona2"));
    mona.confirm().await.unwrap();
    mona.push(PublishMode::Merge).await;
    assert_eq!(github.files(BRANCH)[&path], theirs);
    let content: String = {
        let db = mona.state.db().unwrap();
        let sql = "SELECT content FROM notes WHERE shared";
        db.query_row(sql, [], |row| row.get(0)).unwrap()
    };
    assert_eq!(content, "Theirs", "The user's, from another computer");
}

#[tokio::test]
async fn an_account_that_the_team_never_knew_is_forgotten() {
    let github = FakeGitHub::new();
    let mona = Computer::new(&github, "octocat");
    mona.create(PublishMode::Propose).await.unwrap();
    mona.connect(Some("mona2"));
    assert!(mona.confirm().await.unwrap().is_some());
    assert_eq!(mona.members(), ["mona2"]);
    // The team is still to be created
    mona.push(PublishMode::Merge).await;
    let files = shared(&github, FOLDER);
    assert!(files.contains(&"team.json".into()) && !files.contains(&"members/octocat.json".into()));
}

#[tokio::test]
async fn leaving_a_team_changes_nothing_else() {
    let github = FakeGitHub::new();
    let mona = Computer::new(&github, "octocat");
    assert_eq!(leave(&mona.state).await.unwrap(), None, "Already local");
    mona.create(PublishMode::Merge).await.unwrap();
    mona.push(PublishMode::Propose).await;
    let (files, requests) = (github.files(BRANCH), github.requests().len());

    let left = leave(&mona.state).await.unwrap();
    assert_eq!(
        left.as_deref(),
        Some("https://github.com/acme/tickets/pull/2")
    );
    assert_eq!((mona.team(), mona.members()), (None, Vec::new()));
    assert_eq!(mona.titles(), ["One", "Two"]);
    assert_eq!(
        (github.files(BRANCH), github.requests().len()),
        (files, requests)
    );
}

#[tokio::test]
async fn a_repository_tells_its_team_folders() {
    let github = FakeGitHub::new();
    let mona = Computer::new(&github, "octocat");
    let found = mona
        .check("https://github.com/acme/tickets/issues", None)
        .await
        .unwrap();
    assert_eq!((found.owner.as_str(), found.name.as_str()), (OWNER, NAME));
    assert_eq!(found.branch, BRANCH, "By default");
    assert_eq!(
        (found.is_internal, found.can_write, found.has_more),
        (false, true, false)
    );
    assert_eq!(found.teams, [], "One has an incorrect team.json");

    mona.create(PublishMode::Merge).await.unwrap();
    let team = github.files(BRANCH)[&format!("{FOLDER}/team.json")].clone();
    github.commit("team.json", Some(team.as_bytes()));
    github.commit("not-team.json", Some(team.as_bytes()));
    github.set(|settings| settings.is_internal = true);
    let found = mona.check("acme/tickets", Some(" ")).await.unwrap();
    let folders: Vec<_> = found
        .teams
        .iter()
        .map(|team| team.folder.as_str())
        .collect();
    assert_eq!(folders, [FOLDER, ""]);
    assert_eq!(found.teams[0].name, "Core");
    assert!(found.is_internal);

    github.set(|settings| settings.max_listed = 3);
    assert!(mona.check("acme/tickets", None).await.unwrap().has_more);
}

#[tokio::test]
async fn a_repository_that_cannot_have_a_team_tells_why() {
    let github = FakeGitHub::new();
    let mona = Computer::new(&github, "octocat");
    let why = |result: Result<TeamRepository>| result.unwrap_err().to_string();
    let error = why(mona.check("acme/tickets", Some("nope")).await);
    assert_eq!(error, "The branch nope of acme/tickets was not found");
    let error = why(mona.check("acme/other", None).await);
    assert!(error.contains("or your access to it"), "{error}");
    let error = why(mona.check("acme", None).await);
    assert!(error.contains("owner/name"), "{error}");
    github.set(|settings| settings.is_private = false);
    let error = why(mona.check("acme/tickets", None).await);
    assert!(error.contains("is public"), "{error}");
    github.set(|settings| settings.is_private = true);
    github.clear();
    let error = why(mona.check("acme/tickets", None).await);
    assert!(
        error.contains("add a first file to it on GitHub"),
        "{error}"
    );
}

#[test]
fn repositories_are_recognized_from_their_name_or_url() {
    let expected = Some(("acme".to_string(), "my.repo".to_string()));
    for text in [
        "acme/my.repo",
        " acme/my.repo/ ",
        "https://github.com/acme/my.repo",
        "https://github.com/acme/my.repo.git",
        "https://github.com/acme/my.repo/tree/main/todai",
        "git@github.com:acme/my.repo.git",
        "github.com/acme/my.repo",
    ] {
        assert_eq!(parse_repository(text), expected, "{text}");
    }
    for text in [
        "",
        "acme",
        "acme/",
        "/repo",
        "acme/a/b",
        "https://example.com/acme/repo",
        "acme/..",
        "acme/a b",
    ] {
        assert_eq!(parse_repository(text), None, "{text}");
    }
}

#[tokio::test]
async fn a_push_is_previewed_as_it_will_be() {
    let github = FakeGitHub::new();
    let mona = Computer::new(&github, "Octocat");
    assert_eq!(status(&mona.state).unwrap(), None);
    assert!(pull(&mona.state, &mona.tokens(), &mona.client)
        .await
        .is_err());

    mona.create(PublishMode::Merge).await.unwrap();
    let change = |name: &str, change: ItemChange, state| (name.to_string(), change, state);
    let (added, edited) = (ItemChange::Added, ItemChange::Edited(vec!["title".into()]));
    let to_push = ChangeState::ToPush;
    assert_eq!(
        mona.preview(),
        [
            change("One", added.clone(), to_push),
            change("Two", added.clone(), to_push)
        ]
    );
    assert_eq!(mona.status().to_push, 2);

    mona.push(PublishMode::Merge).await;
    assert_eq!((mona.preview(), mona.status().to_push), (vec![], 0));

    mona.change("UPDATE tickets SET title = '1', updated_by = NULL WHERE title = 'One'");
    mona.change("UPDATE tickets SET title = '2', updated_by = NULL WHERE title = 'Two'");
    mona.push(PublishMode::Propose).await;
    let in_review = ChangeState::InReview;
    assert_eq!(
        mona.preview(),
        [
            change("1", edited.clone(), in_review),
            change("2", edited.clone(), in_review)
        ]
    );

    // One more change, and one undone
    mona.change("UPDATE tickets SET title = 'One', updated_by = NULL WHERE title = '1'");
    mona.change("UPDATE tickets SET title = 'II', updated_by = NULL WHERE title = '2'");
    assert_eq!(
        mona.preview(),
        [
            change("1", edited.clone(), ChangeState::Undone),
            change("II", edited, to_push)
        ]
    );
    assert_eq!((mona.status().to_push, mona.status().in_review), (2, 2));
}

#[tokio::test]
async fn reviewers_are_asked_also_when_nothing_else_changed() {
    let github = FakeGitHub::new();
    let mona = Computer::new(&github, "Octocat");
    mona.create(PublishMode::Merge).await.unwrap();
    let url = "https://github.com/acme/tickets/pull/2".to_string();
    let proposed = |refusal: Option<&str>| PushOutcome::Proposed {
        files: 2,
        url: url.clone(),
        refusal: refusal.map(String::from),
    };
    assert_eq!(mona.ask(&[]).await, proposed(None));
    assert_eq!(github.reviewers(), Vec::<String>::new());
    assert_eq!(mona.ask(&[]).await, PushOutcome::NothingToPush);

    assert_eq!(mona.ask(&["hubot"]).await, proposed(None));
    assert_eq!(github.reviewers(), ["hubot"]);
    // The changes are proposed all the same.
    mona.rename_all("Renamed");
    let refused = mona.ask(&[STRANGER]).await;
    assert_eq!(refused, proposed(Some(NOT_A_COLLABORATOR)));
    assert_eq!(mona.status().to_push, 0);
}

#[tokio::test]
async fn a_conflict_tells_both_values_and_who_changed_it() {
    let github = FakeGitHub::new();
    let mona = Computer::new(&github, "Octocat");
    mona.create(PublishMode::Merge).await.unwrap();
    mona.change(
        "DELETE FROM tickets WHERE title = 'Two';
        INSERT INTO sprints (id, name, start_day, end_day, created_at, updated_at) VALUES
            ('0194a0c0-0000-7000-8000-000000000001', 'First', '2026-12-01', '2026-12-14', 1800000000, 1800000000),
            ('0194a0c0-0000-7000-8000-000000000002', 'Second', '2026-12-15', '2026-12-28', 1800000000, 1800000000);",
    );
    mona.push(PublishMode::Merge).await;
    let hubot = Computer::new(&github, "Hubot");
    hubot.join().await.unwrap();

    let plan = |computer: &Computer, title: &str, sprint: u8| {
        computer.change(&format!(
            "UPDATE tickets SET title = '{title}', updated_by = NULL,
                sprint_id = '0194a0c0-0000-7000-8000-00000000000{sprint}'"
        ));
    };
    plan(&hubot, "Theirs", 1);
    // The active workspace is now the one that joined.
    let pushed = hubot.push(PublishMode::Merge).await;
    assert!(matches!(pushed, PushOutcome::Merged { .. }), "{pushed:?}");
    plan(&mona, "Mine", 2);
    assert_eq!(mona.pull().await.conflicts, 2);

    let link = current_link(&mona.state).unwrap();
    let conflicts = sync::describe_conflicts(&mona.state, &link).unwrap();
    let told: Vec<_> = conflicts
        .iter()
        .map(|described| {
            let conflict = &described.conflict;
            (
                conflict.field.as_str(),
                conflict.local.clone(),
                conflict.team.clone(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            ("sprintId", json!("Second"), json!("First")),
            ("title", json!("Mine"), json!("Theirs"))
        ]
    );
    let first = &conflicts[0];
    assert_eq!((first.kind, first.name.as_str()), ("ticket", "Mine"));
    assert_eq!(first.team_author.as_deref(), Some("hubot"));
}
