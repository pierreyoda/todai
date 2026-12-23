//! Members of a team synchronizing their workspaces, each on their own computer.

use std::{future::Future, path::PathBuf, sync::Arc, time::Duration};

use rusqlite::params;
use uuid::Uuid;

use super::{
    super::{
        contract::TestTeam,
        links::TeamLocation,
        memory::{MemoryStorage, MemoryTeam},
        storage::StorageProblem,
        testing::{
            file_with, parse, FILES, OTHER, PAGE, SPRINT_PAGE, TAG, TICKET_PAGE, TICKET_PATH,
        },
    },
    *,
};
use crate::{
    database::{self, models::DbWorkspaceBackup},
    github::{
        fake::{own_branch, FakeGitHub, BRANCH, FOLDER, NAME, OWNER},
        real::RealGitHub,
        repository::Location,
    },
};

const NOW: i64 = 1_800_000_000;

/// A team folder with only `team.json`, in a storage with or without proposals.
fn team(has_proposals: bool) -> MemoryTeam {
    let team = MemoryTeam::new(has_proposals);
    team.write(TEAM_PATH, FILES[7].1);
    team
}

/// A member's workspace, linked to the team, and another one.
struct Computer<S = MemoryStorage> {
    dir: tempfile::TempDir,
    state: Arc<AppState>,
    link: TeamLink,
    other_workspace: String,
    storage: S,
}

fn computer<T: TestTeam>(team: &T, login: &str) -> Computer<T::Member> {
    let dir = tempfile::tempdir().unwrap();
    let app_db = database::open_test_database(&database::APP);
    let create = |name: &str| {
        let path = dir.path().join(format!("{name}.sqlite3"));
        workspaces::create(&app_db, name, &path, NOW).unwrap()
    };
    let (workspace, db) = create("Team");
    let (other, _) = create("Other");
    workspaces::set_active(&app_db, &workspace.id, NOW).unwrap();
    // As the GitHub CLI spells it
    workspaces::set_github_login(&app_db, &workspace.id, Some(&login.to_uppercase())).unwrap();
    let link = TeamLink {
        id: Uuid::now_v7().to_string(),
        workspace_id: workspace.id,
        member: Member {
            login: login.try_into().unwrap(),
            github_id: 1,
            name: None,
        },
        team: match parse(TEAM_PATH, FILES[7].1) {
            TeamFile::Team(team) => team,
            other => panic!("Not a team: {other:?}"),
        },
    };
    let located = LocatedLink {
        link: link.clone(),
        location: TeamLocation::GitHub(Location::new(OWNER, NAME, BRANCH, FOLDER).unwrap()),
    };
    links::insert(&app_db, &located).unwrap();
    let backups_dir = dir.path().join("backups");
    Computer {
        state: Arc::new(AppState::new(app_db, Some(db), backups_dir)),
        link,
        other_workspace: other.id,
        storage: team.member(login),
        dir,
    }
}

impl<S: Storage> Computer<S> {
    async fn pull(&self) -> PullOutcome {
        self.try_pull().await.unwrap()
    }

    async fn try_pull(&self) -> Result<PullOutcome> {
        pull(&self.state, &self.link, &self.storage).await
    }

    async fn try_push(&self, mode: PublishMode) -> Result<PushOutcome> {
        push(&self.state, &self.link, &self.storage, mode).await
    }

    /// Changes the user of the link, connected as they now are.
    fn change_member(&mut self, change: impl FnOnce(&mut Member)) {
        change(&mut self.link.member);
        let app_db = self.state.app_db();
        let mut located = links::get(&app_db, &self.link.workspace_id).unwrap();
        located.link = self.link.clone();
        links::replace(&app_db, &located).unwrap();
        let login = Some(self.link.member.login.as_str());
        workspaces::set_github_login(&app_db, &self.link.workspace_id, login).unwrap();
    }

    /// Pushes to the team version.
    async fn push(&self) -> usize {
        match self.try_push(PublishMode::Merge).await.unwrap() {
            PushOutcome::Merged { files } => files,
            outcome => panic!("Not merged: {outcome:?}"),
        }
    }

    async fn propose(&self) -> usize {
        match self.try_push(PublishMode::Propose).await.unwrap() {
            PushOutcome::Proposed {
                files,
                refusal: None,
                ..
            } => files,
            outcome => panic!("Not proposed: {outcome:?}"),
        }
    }

    fn status(&self) -> SyncStatus {
        status(&self.state, &self.link).unwrap()
    }

    fn proposal_state(&self) -> Option<ProposalState> {
        self.status().proposal.map(|proposal| proposal.state)
    }

    fn conflicts(&self) -> Vec<ConflictRecord> {
        conflicts(&self.state, &self.link).unwrap()
    }

    /// The fields in conflict.
    fn asked(&self) -> Vec<String> {
        self.conflicts()
            .into_iter()
            .map(|record| record.conflict.field)
            .collect()
    }

    fn resolve(&self, id: &str, field: &str, side: Side) {
        resolve(&self.state, &self.link, &self.path(id), field, side).unwrap();
    }

    fn execute(&self, sql: &str) {
        self.state.db().unwrap().execute_batch(sql).unwrap();
    }

    /// Adds a ticket as the app does, returning its ID.
    fn add(&self, title: &str) -> String {
        let id = Uuid::now_v7().to_string();
        self.state
            .db()
            .unwrap()
            .execute(
                "INSERT INTO tickets (id, title, position, created_at, updated_at) VALUES (?1, ?2, '80', ?3, ?3)",
                params![id, title, NOW],
            )
            .unwrap();
        id
    }

    /// Changes a ticket as the app does.
    fn set(&self, id: &str, changes: &str) {
        update(&self.state, id, changes);
    }

    fn items(&self) -> Vec<TeamFile> {
        let mut items = store::load(&self.state.db().unwrap(), &self.link.member.login).unwrap();
        items.retain(|item| !matches!(item, TeamFile::Member(_)));
        items
    }

    fn members(&self) -> Vec<String> {
        let members = store::load(&self.state.db().unwrap(), &self.link.member.login).unwrap();
        let logins = members.into_iter().filter_map(|item| match item {
            TeamFile::Member(member) => Some(member.login.to_string()),
            _ => None,
        });
        logins.collect()
    }

    fn ticket(&self, id: &str) -> TeamFile {
        let suffix = format!("{id}.json");
        let mut items = self.items().into_iter();
        items
            .find(|item| item.path().to_string().ends_with(&suffix))
            .expect("a ticket")
    }

    fn path(&self, id: &str) -> String {
        self.ticket(id).path().to_string()
    }

    fn get(&self, id: &str, field: &str) -> Value {
        value(&self.ticket(id), field).unwrap()
    }

    fn title(&self, id: &str) -> String {
        self.get(id, "title").as_str().unwrap().into()
    }

    fn backups(&self) -> Vec<DbWorkspaceBackup> {
        backups::list(&self.state.app_db(), &self.link.workspace_id).unwrap()
    }

    fn backup_kinds(&self) -> Vec<String> {
        self.backups()
            .into_iter()
            .map(|backup| backup.kind)
            .collect()
    }
}

fn update(state: &AppState, id: &str, changes: &str) {
    let sql = format!(
        "UPDATE tickets SET {changes}, updated_at = updated_at + 1, updated_by = NULL WHERE id = '{id}'"
    );
    assert_eq!(state.db().unwrap().execute(&sql, []).unwrap(), 1);
}

/// Two members having the same ticket, whose ID is returned.
async fn sharing<T: TestTeam>(team: &T) -> (Computer<T::Member>, Computer<T::Member>, String) {
    let (alice, bob) = (computer(team, "alice"), computer(team, "bob"));
    let id = alice.add("Export");
    alice.push().await;
    bob.pull().await;
    (alice, bob, id)
}

/// The same, once Bob pushed `theirs` and Alice pulled it after `ours`.
async fn diverging(ours: &str, theirs: &str) -> (MemoryTeam, Computer, Computer, String) {
    let team = team(false);
    let (alice, bob, id) = sharing(&team).await;
    alice.set(&id, ours);
    bob.set(&id, theirs);
    bob.push().await;
    alice.pull().await;
    (team, alice, bob, id)
}

#[tokio::test]
async fn two_workspaces_exchange_all_their_items() {
    for has_proposals in [false, true] {
        let team = team(has_proposals);
        let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
        for (at, text) in &FILES[1..7] {
            store::save(
                &alice.state.db().unwrap(),
                &parse(at, text),
                &alice.link.member.login,
            )
            .unwrap();
        }
        assert_eq!(alice.items().len(), 6);
        alice.pull().await;
        // Never shared, as it's deleted
        assert_eq!(alice.status().to_push, 6, "With her own member file");
        alice.execute("UPDATE chantiers SET deleted_at = NULL");
        assert_eq!(alice.status().to_push, 7);
        assert_eq!(alice.push().await, 7);
        assert_eq!(alice.status().to_push, 0);
        assert_eq!(team.contents()[TICKET_PATH], FILES[4].1);

        let pulled = bob.pull().await;
        assert_eq!((pulled.changed, pulled.conflicts), (6, 0));
        assert_eq!(bob.items(), alice.items());

        // And back
        let id = bob.add("From Bob");
        assert_eq!(bob.push().await, 2);
        alice.pull().await;
        assert_eq!(alice.items(), bob.items());
        assert_eq!(alice.get(&id, "createdBy"), json!("bob"));
        assert_eq!(alice.members(), ["alice", "bob"]);
        assert_eq!(bob.members(), ["alice", "bob"]);
    }
}

#[tokio::test]
async fn a_pull_only_reads_the_files_that_changed() {
    let team = team(false);
    let (alice, bob, id) = sharing(&team).await;
    alice.add("Another one");
    alice.set(&id, "title = 'New'");
    alice.push().await;

    bob.storage.take_requests();
    bob.pull().await;
    let read = |requests: Vec<String>| -> Vec<String> {
        let requests = requests.into_iter();
        requests
            .filter(|request| request.starts_with("read"))
            .collect()
    };
    let requests = read(bob.storage.take_requests());
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].matches("tickets/").count(), 2);
    assert!(!requests[0].contains("members/") && !requests[0].contains(TEAM_PATH));

    let pulled = bob.pull().await;
    assert_eq!(read(bob.storage.take_requests()), [""; 0]);
    assert_eq!(pulled.changed, 0);
}

#[tokio::test]
async fn a_failed_request_changes_nothing() {
    for request in ["proposal", "list", "read", "publish"] {
        let team = team(false);
        let (alice, bob, id) = sharing(&team).await;
        alice.set(&id, "title = 'New'");
        alice.push().await;
        bob.set(&id, "day = '2027-01-01'");
        let is_push = request == "publish";
        if is_push {
            bob.pull().await;
        }
        let (items, status) = (bob.items(), bob.status());
        bob.storage.during(request, |team| team.set_offline(true));
        let failed = if is_push {
            bob.try_push(PublishMode::Merge).await.map(|_| ())
        } else {
            bob.try_pull().await.map(|_| ())
        };
        let error = failed.unwrap_err();
        assert!(
            matches!(error, TodaiError::Storage(StorageProblem::Offline)),
            "{error:?}"
        );
        assert_eq!(bob.items(), items, "{request}");
        assert_eq!(bob.status().to_push, status.to_push);

        // Everything is still there to synchronize
        team.set_offline(false);
        bob.push().await;
        assert_eq!(bob.title(&id), "New");
        assert_eq!(bob.get(&id, "day"), json!("2027-01-01"));
    }
}

#[tokio::test]
async fn a_pull_that_changes_the_workspace_backs_it_up_first() {
    let team = team(false);
    let (alice, bob, id) = sharing(&team).await;
    assert_eq!(bob.backup_kinds(), [""; 0], "Nothing to lose when joining");
    bob.pull().await;
    assert_eq!(bob.backup_kinds(), [""; 0], "Nothing changed");
    let carol = computer(&team, "carol");
    carol.push().await;
    assert_eq!(bob.pull().await.changed, 0);
    assert_eq!(bob.backup_kinds(), [""; 0], "Only a new member");

    workspaces::set_auto_backup(&bob.state.app_db(), &bob.link.workspace_id, true, 2).unwrap();
    for title in ["1", "2", "3"] {
        alice.set(&id, &format!("title = '{title}'"));
        alice.push().await;
        bob.pull().await;
    }
    // Only the last ones are kept
    assert_eq!(bob.backup_kinds(), ["pre_pull", "pre_pull"]);
    let path = PathBuf::from(&bob.backups()[0].path);
    assert!(path.starts_with(bob.dir.path().canonicalize().unwrap()));
    let backup = database::open_read_only(path, &database::WORKSPACE).unwrap();
    let title: String = backup
        .query_row("SELECT title FROM tickets", [], |row| row.get(0))
        .unwrap();
    assert_eq!(title, "2");
}

#[tokio::test]
async fn nothing_is_published_without_changes() {
    let team = team(false);
    let (alice, _bob, id) = sharing(&team).await;
    alice.storage.take_requests();
    // Changed, then changed back
    alice.set(&id, "title = 'New'");
    assert_eq!(alice.status().to_push, 1);
    alice.set(&id, "title = 'Export'");
    assert_eq!(alice.status().to_push, 0);
    for mode in [PublishMode::Merge, PublishMode::Propose] {
        assert_eq!(
            alice.try_push(mode).await.unwrap(),
            PushOutcome::NothingToPush
        );
    }
    let requests = alice.storage.take_requests();
    assert!(requests
        .iter()
        .all(|request| !request.starts_with("publish")));
}

#[tokio::test]
async fn a_push_that_was_interrupted_is_completed_by_the_next_one() {
    for mode in [PublishMode::Merge, PublishMode::Propose] {
        let team = team(true);
        let alice = computer(&team, "alice");
        let id = alice.add("Export");
        // Published, but todai doesn't get to know
        let (state, other) = (alice.state.clone(), alice.other_workspace.clone());
        alice.storage.during("publish", move |_| {
            workspaces::set_active(&state.app_db(), &other, NOW).unwrap();
        });
        assert!(alice.try_push(mode).await.is_err());

        workspaces::set_active(&alice.state.app_db(), &alice.link.workspace_id, NOW).unwrap();
        let outcome = alice.try_push(mode).await.unwrap();
        // todai can only tell what's in the team version
        let is_expected = match mode {
            PublishMode::Merge => outcome == PushOutcome::NothingToPush,
            PublishMode::Propose => matches!(outcome, PushOutcome::Proposed { files: 2, .. }),
        };
        assert!(is_expected, "{outcome:?}");
        assert_eq!(alice.status().to_push, 0);
        assert_eq!(alice.conflicts(), []);
        let files = match mode {
            PublishMode::Merge => team.contents(),
            PublishMode::Propose => team.proposed("alice"),
        };
        assert!(files.contains_key(&alice.path(&id)));
    }
}

#[tokio::test]
async fn a_change_by_a_teammate_during_a_push_is_merged_first() {
    let team = team(false);
    let (alice, bob, id) = sharing(&team).await;
    alice.set(&id, "title = 'New'");
    let mut theirs = bob.ticket(&id).fields().unwrap();
    theirs.insert("urgent".into(), json!(true));
    theirs.insert(UPDATED_BY.into(), json!("bob"));
    let path = bob.path(&id);
    let content = TeamFile::from_fields(&path.parse().unwrap(), theirs)
        .unwrap()
        .to_text()
        .unwrap();
    alice
        .storage
        .during("publish", move |team| team.write(&path, &content));

    assert_eq!(alice.push().await, 1);
    bob.pull().await;
    for computer in [&alice, &bob] {
        assert_eq!(computer.title(&id), "New");
        assert_eq!(computer.get(&id, "urgent"), json!(true));
    }
}

#[tokio::test]
async fn a_conflict_found_during_a_push_stops_it() {
    let team = team(false);
    let (alice, bob, id) = sharing(&team).await;
    alice.set(&id, "title = 'Ours'");
    let path = bob.path(&id);
    let content = team.contents()[&path].replace("Export", "Theirs");
    alice
        .storage
        .during("publish", move |team| team.write(&path, &content));
    let outcome = alice.try_push(PublishMode::Merge).await.unwrap();
    assert_eq!(outcome, PushOutcome::Conflicts { count: 1 });
    bob.pull().await;
    assert_eq!(bob.title(&id), "Theirs");
}

#[tokio::test]
async fn a_push_gives_up_when_the_team_keeps_changing() {
    let team = team(false);
    let (alice, _bob, id) = sharing(&team).await;
    alice.set(&id, "title = 'New'");
    let path = alice.path(&id);
    let content = team.contents()[&path].clone();
    for _ in 0..PUSH_ATTEMPTS {
        let (path, content) = (path.clone(), content.clone());
        alice
            .storage
            .during("publish", move |team| team.write(&path, &content));
    }
    let error = alice.try_push(PublishMode::Merge).await.unwrap_err();
    assert!(matches!(error, TodaiError::TeamTooBusy), "{error:?}");
    assert_eq!(alice.push().await, 1);
}

#[tokio::test]
async fn different_fields_are_merged_without_a_question() {
    let (_team, alice, bob, id) = diverging("title = 'New'", "assignee = 'bob'").await;
    assert_eq!(alice.conflicts(), []);
    assert_eq!(
        (alice.title(&id), alice.get(&id, "assignee")),
        ("New".into(), json!("bob"))
    );
    assert_eq!(alice.push().await, 1);
    bob.pull().await;
    assert_eq!(bob.items(), alice.items());
}

#[tokio::test]
async fn a_conflict_is_kept_until_it_is_resolved() {
    let (team, alice, _bob, id) = diverging("title = 'Ours'", "title = 'Theirs', urgent = 1").await;
    let expected = ConflictRecord {
        path: alice.path(&id),
        conflict: Conflict {
            field: "title".into(),
            base: json!("Export"),
            local: json!("Ours"),
            team: json!("Theirs"),
        },
        team_author: Some("bob".into()),
    };
    // The local value stays, with the other changes of the team
    assert_eq!(alice.conflicts(), std::slice::from_ref(&expected));
    assert_eq!(
        (alice.title(&id), alice.get(&id, "urgent")),
        ("Ours".into(), json!(true))
    );

    alice.storage.take_requests();
    for _ in 0..2 {
        let outcome = alice.try_push(PublishMode::Merge).await.unwrap();
        assert_eq!(outcome, PushOutcome::Conflicts { count: 1 });
    }
    let requests = alice.storage.take_requests();
    assert!(requests
        .iter()
        .all(|request| !request.starts_with("publish")));
    assert_eq!(alice.conflicts(), [expected]);
    assert!(team.contents()[&alice.path(&id)].contains("Theirs"));
}

#[tokio::test]
async fn the_user_picks_a_side() {
    let (_team, alice, bob, id) = diverging("title = 'Ours'", "title = 'Theirs'").await;
    alice.resolve(&id, "title", Side::Local);
    assert_eq!((alice.conflicts(), alice.status().to_push), (vec![], 1));
    assert_eq!(alice.push().await, 1);
    bob.pull().await;
    assert_eq!(
        (bob.title(&id), bob.get(&id, UPDATED_BY)),
        ("Ours".into(), json!("alice"))
    );

    let (_team, alice, bob, id) = diverging("title = 'Ours'", "title = 'Theirs'").await;
    alice.resolve(&id, "title", Side::Team);
    assert_eq!((alice.conflicts(), alice.status().to_push), (vec![], 0));
    assert_eq!(alice.items(), bob.items());

    // Once is enough
    let path = alice.path(&id);
    assert!(resolve(&alice.state, &alice.link, &path, "title", Side::Local).is_err());
}

#[tokio::test]
async fn a_conflict_follows_what_both_sides_do_next() {
    let (_team, alice, bob, id) = diverging("title = 'Ours'", "title = 'Theirs'").await;
    // Another change of the team
    bob.set(&id, "title = 'Theirs again', urgent = 1");
    bob.push().await;
    alice.set(&id, "title = 'Ours again'");
    alice.pull().await;
    let conflicts = alice.conflicts();
    assert_eq!(conflicts.len(), 1);
    let conflict = &conflicts[0].conflict;
    assert_eq!(
        (&conflict.base, &conflict.local, &conflict.team),
        (
            &json!("Export"),
            &json!("Ours again"),
            &json!("Theirs again")
        )
    );
    // One that isn't about the title keeps it
    bob.set(&id, "urgent = 0");
    bob.push().await;
    alice.pull().await;
    assert_eq!(alice.conflicts(), conflicts);

    // Resolved by hand
    alice.set(&id, "title = 'Theirs again'");
    assert_eq!((alice.conflicts(), alice.status().conflicts), (vec![], 0));

    // Or by the team, going back to the previous value
    let (_team, alice, bob, id) = diverging("title = 'Ours'", "title = 'Theirs'").await;
    bob.set(&id, "title = 'Export'");
    bob.push().await;
    alice.pull().await;
    assert_eq!(
        (alice.conflicts(), alice.title(&id)),
        (vec![], "Ours".into())
    );
    assert_eq!(alice.push().await, 1);
}

#[tokio::test]
async fn a_deletion_and_an_edit_are_one_question() {
    const DELETE: &str = "deleted_at = 1800000009";
    const EDIT: &str = "title = 'Edited', description = 'Edited'";
    for (ours, theirs) in [(DELETE, EDIT), (EDIT, DELETE)] {
        for side in [Side::Local, Side::Team] {
            let (_team, alice, bob, id) = diverging(ours, theirs).await;
            assert_eq!(alice.asked(), [DELETED_AT]);
            assert_eq!(alice.get(&id, DELETED_AT).is_null(), ours == EDIT);
            // Still so after a pull
            alice.pull().await;
            assert_eq!(alice.asked(), [DELETED_AT]);

            alice.resolve(&id, DELETED_AT, side);
            assert_eq!(alice.conflicts(), []);
            alice.try_push(PublishMode::Merge).await.unwrap();
            bob.pull().await;
            let is_deleted = (side == Side::Local) == (ours == DELETE);
            for computer in [&alice, &bob] {
                assert_eq!(!computer.get(&id, DELETED_AT).is_null(), is_deleted);
                assert_eq!(computer.title(&id), "Edited", "To restore it, if deleted");
            }
        }
    }
}

#[tokio::test]
async fn an_old_copy_does_not_restore_a_deleted_ticket() {
    let team = team(false);
    let (alice, bob, id) = sharing(&team).await;
    alice.set(&id, "deleted_at = 1800000009");
    alice.push().await;
    bob.add("Another one");
    bob.push().await;
    for computer in [&alice, &bob] {
        computer.pull().await;
        assert!(!computer.get(&id, DELETED_AT).is_null());
    }
}

#[tokio::test]
async fn a_ticket_deleted_before_it_was_shared_stays_private() {
    let team = team(true);
    let alice = computer(&team, "alice");
    let id = alice.add("Mistake");
    let path = alice.path(&id);
    alice.propose().await;
    assert!(team.proposed("alice").contains_key(&path));
    // Also when it was only proposed
    alice.set(&id, "deleted_at = 1800000009");
    assert_eq!(alice.status().to_push, 1);
    alice.propose().await;
    assert!(!team.proposed("alice").contains_key(&path));
    assert_eq!(alice.status().to_push, 0);
}

#[tokio::test]
async fn an_incorrect_file_is_ignored_and_never_overwritten() {
    let team = team(false);
    let (alice, bob, id) = sharing(&team).await;
    let path = alice.path(&id);
    let correct = team.contents()[&path].clone();
    team.write(&path, "<<<<<<< HEAD");
    team.write("tags/red.json", "{}");
    team.write_binary(&format!("tags/{OTHER}.json"));
    team.write("README.md", "Not ours");
    // E.g. from a newer version of todai, with the same format
    team.write("future.json", "{ \"formatVersion\": 9 }");
    let added = bob.add("Another one");
    bob.push().await;

    alice.set(&id, "title = 'Ours'");
    alice.pull().await;
    assert_eq!(
        alice.title(&added),
        "Another one",
        "The other files are pulled"
    );
    assert_eq!(alice.title(&id), "Ours");
    let incorrect = alice.status().incorrect;
    let paths: Vec<&str> = incorrect.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            &format!("tags/{OTHER}.json"),
            "tags/red.json",
            path.as_str()
        ]
    );
    assert_eq!(incorrect[0].cause, "it isn't text");
    assert!(
        incorrect[2].cause.contains("line 1"),
        "{}",
        incorrect[2].cause
    );

    assert_eq!(alice.status().to_push, 0);
    alice.try_push(PublishMode::Merge).await.unwrap();
    assert_eq!(team.contents()[&path], "<<<<<<< HEAD");
    assert_eq!(team.contents()["future.json"], "{ \"formatVersion\": 9 }");

    // Once fixed, it's merged with what was last synchronized
    team.write(
        &path,
        &correct.replace("\"urgent\": false", "\"urgent\": true"),
    );
    alice.pull().await;
    assert_eq!(alice.status().incorrect.len(), 2);
    assert_eq!(
        (alice.conflicts(), alice.title(&id)),
        (vec![], "Ours".into())
    );
    assert_eq!(alice.get(&id, "urgent"), json!(true));
}

#[tokio::test]
async fn a_file_that_only_the_database_refuses_is_incorrect_too() {
    let team = team(false);
    let alice = computer(&team, "alice");
    store::save(
        &alice.state.db().unwrap(),
        &parse(TICKET_PATH, FILES[4].1),
        &alice.link.member.login,
    )
    .unwrap();
    alice.push().await;
    // Copied by hand, with the ID of its link
    let ticket = team.contents()[TICKET_PATH].clone();
    let id = parse(TICKET_PATH, &ticket).fields().unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let copy = TICKET_PATH.replace(&id, OTHER);
    team.write(&copy, &ticket.replace(&id, OTHER));
    // And the same one, in another month
    let moved = TICKET_PATH.replace("2026-12", "2026-11");
    let content = ticket.replace(
        "\"createdAt\": \"2026-12-21T21:18:00Z\"",
        "\"createdAt\": \"2026-11-21T21:18:00Z\"",
    );
    team.write(&moved, &content);
    let added = computer(&team, "bob");
    let added_id = added.add("Another one");
    added.push().await;

    alice.pull().await;
    assert_eq!(alice.title(&added_id), "Another one");
    assert_eq!(alice.items().len(), 2);
    let incorrect = alice.status().incorrect;
    let paths: Vec<&String> = incorrect.iter().map(|file| &file.path).collect();
    assert_eq!(paths, [&moved, &copy]);
    assert_eq!(alice.status().to_push, 0);
}

#[tokio::test]
async fn a_folder_that_is_not_the_team_s_anymore_is_refused() {
    let id = "0194a0c0-0000-7000-8000-000000000001";
    let newer = r#"{"formatVersion":2,"teams":[]}"#.to_string();
    let other = FILES[7].1.replace(id, OTHER);
    for content in [Some(newer), Some(other), Some("{".into()), None] {
        let team = team(false);
        let (alice, bob, ticket) = sharing(&team).await;
        alice.set(&ticket, "title = 'New'");
        alice.push().await;
        bob.add("Another one");
        match &content {
            Some(content) => team.write(TEAM_PATH, content),
            None => team.delete(TEAM_PATH),
        }
        let before = team.contents();
        assert!(bob.try_pull().await.is_err());
        let error = bob.try_push(PublishMode::Merge).await.unwrap_err();
        let is_newer = content
            .as_ref()
            .is_some_and(|content| content.contains("teams"));
        assert_eq!(
            matches!(error, TodaiError::NewerTeamFormat(2)),
            is_newer,
            "{error:?}"
        );
        assert_eq!(
            (bob.title(&ticket), team.contents()),
            ("Export".into(), before)
        );
    }
}

#[tokio::test]
async fn members_only_write_their_own_file() {
    let team = team(false);
    let (alice, mut bob, _id) = sharing(&team).await;
    bob.change_member(|member| member.name = Some("Bob".into()));
    assert_eq!(bob.push().await, 1);
    alice.pull().await;
    let name = |computer: &Computer| -> Option<String> {
        let db = computer.state.db().unwrap();
        db.query_row("SELECT name FROM members WHERE login = 'bob'", [], |row| {
            row.get(0)
        })
        .unwrap()
    };
    assert_eq!(name(&alice).as_deref(), Some("Bob"));

    // Changed here by mistake
    alice.execute("UPDATE members SET name = 'Robert' WHERE login = 'bob'");
    assert_eq!(alice.status().to_push, 0);

    team.delete("members/bob.json");
    alice.pull().await;
    assert_eq!(alice.members(), ["alice"], "Bob left");
    assert_eq!(bob.push().await, 1, "Or not");
}

#[tokio::test]
async fn an_item_removed_by_hand_is_kept_to_push_again() {
    let team = team(false);
    let (alice, _bob, id) = sharing(&team).await;
    let path = alice.path(&id);
    team.delete(&path);
    alice.pull().await;
    assert_eq!(
        (alice.title(&id), alice.status().to_push),
        ("Export".into(), 1)
    );
    alice.push().await;
    assert!(team.contents().contains_key(&path));
}

#[tokio::test]
async fn a_proposal_waits_until_it_is_accepted() {
    let team = team(true);
    let (alice, bob, id) = sharing(&team).await;
    alice.set(&id, "title = 'New'");
    assert_eq!(alice.propose().await, 1);
    let status = alice.status();
    assert_eq!((status.to_push, status.in_review), (0, 1));
    let proposal = status.proposal.unwrap();
    assert_eq!(
        (proposal.url.as_str(), proposal.is_outdated),
        ("memory://alice", false)
    );
    bob.pull().await;
    assert_eq!(bob.title(&id), "Export", "Teammates don't have it yet");
    // Pulling again, or pushing without other changes, changes nothing
    assert_eq!(alice.pull().await.changed, 0);
    let outcome = alice.try_push(PublishMode::Propose).await.unwrap();
    assert_eq!(outcome, PushOutcome::NothingToPush);

    // Other changes are added to it
    let added = alice.add("Another one");
    assert_eq!((alice.status().to_push, alice.status().in_review), (1, 1));
    assert_eq!(alice.propose().await, 2);

    team.accept("alice");
    alice.pull().await;
    let status = alice.status();
    assert_eq!(
        (status.to_push, status.in_review, status.proposal),
        (0, 0, None)
    );
    bob.pull().await;
    assert_eq!(
        (bob.title(&id), bob.title(&added)),
        ("New".into(), "Another one".into())
    );
}

#[tokio::test]
async fn an_open_proposal_can_be_merged_without_other_changes() {
    let team = team(true);
    let (alice, bob, id) = sharing(&team).await;
    alice.set(&id, "title = 'New'");
    alice.propose().await;
    assert_eq!(alice.push().await, 1);
    assert_eq!(alice.proposal_state(), None);
    bob.pull().await;
    assert_eq!(bob.title(&id), "New");
}

#[tokio::test]
async fn a_refused_merge_stays_proposed() {
    let team = team(true);
    let (alice, _bob, id) = sharing(&team).await;
    team.require_reviews();
    alice.set(&id, "title = 'New'");
    let outcome = alice.try_push(PublishMode::Merge).await.unwrap();
    assert!(
        matches!(
            outcome,
            PushOutcome::Proposed {
                refusal: Some(_),
                ..
            }
        ),
        "{outcome:?}"
    );
    assert_eq!((alice.status().to_push, alice.status().in_review), (0, 1));
}

#[tokio::test]
async fn a_change_made_after_a_proposal_stays_once_it_is_accepted() {
    let team = team(true);
    let (alice, bob, id) = sharing(&team).await;
    let tag = |computer: &Computer| computer.get(&id, "tagIds");
    alice.set(&id, "title = 'Proposed'");
    alice.execute(&format!(
        "INSERT INTO ticket_tags VALUES ('{id}', '{OTHER}')"
    ));
    alice.propose().await;
    alice.set(&id, "title = 'Since'");
    alice.execute("DELETE FROM ticket_tags");
    team.accept("alice");
    alice.pull().await;
    assert_eq!(
        (alice.conflicts(), alice.title(&id)),
        (vec![], "Since".into())
    );
    assert_eq!(tag(&alice), json!([]), "The tag doesn't return");
    assert_eq!(alice.push().await, 1);
    bob.pull().await;
    assert_eq!((bob.title(&id), tag(&bob)), ("Since".into(), json!([])));
}

#[tokio::test]
async fn what_a_teammate_changed_in_an_accepted_proposal_is_not_a_conflict() {
    let team = team(true);
    let (alice, bob, id) = sharing(&team).await;
    alice.set(&id, "title = 'Proposed'");
    alice.propose().await;
    team.accept("alice");
    bob.pull().await;
    bob.set(&id, "title = 'Theirs'");
    bob.push().await;
    alice.pull().await;
    assert_eq!(
        (alice.conflicts(), alice.title(&id)),
        (vec![], "Theirs".into())
    );
}

#[tokio::test]
async fn a_proposal_is_outdated_once_the_team_changes_its_files() {
    let team = team(true);
    let (alice, bob, id) = sharing(&team).await;
    alice.set(&id, "title = 'New'");
    alice.propose().await;
    let is_outdated = || alice.status().proposal.unwrap().is_outdated;

    bob.add("Another one");
    bob.push().await;
    alice.pull().await;
    assert!(!is_outdated());

    bob.set(&id, "urgent = 1");
    bob.push().await;
    alice.pull().await;
    assert!(is_outdated());
    assert_eq!(alice.status().to_push, 1);
    alice.pull().await;
    assert!(is_outdated());

    alice.propose().await;
    assert!(!is_outdated());
    team.accept("alice");
    bob.pull().await;
    assert_eq!(
        (bob.title(&id), bob.get(&id, "urgent")),
        ("New".into(), json!(true))
    );
}

#[tokio::test]
async fn a_rejected_proposal_can_be_pushed_again() {
    let team = team(true);
    let (alice, _bob, id) = sharing(&team).await;
    alice.set(&id, "title = 'New'");
    alice.propose().await;
    team.reject("alice");
    for _ in 0..2 {
        alice.pull().await;
        assert_eq!(alice.proposal_state(), Some(ProposalState::Closed));
        assert_eq!(alice.title(&id), "New");
        assert_eq!((alice.status().to_push, alice.status().in_review), (1, 0));
    }
    assert_eq!(alice.propose().await, 1);
    assert_eq!(alice.proposal_state(), Some(ProposalState::Open));
}

#[tokio::test]
async fn the_changes_of_a_rejected_proposal_can_be_discarded() {
    let team = team(true);
    let (alice, _bob, id) = sharing(&team).await;
    let discard = || discard_closed_proposal(&alice.state, &alice.link);
    alice.set(&id, "title = 'New'");
    let added = alice.add("Another one");
    alice.propose().await;
    assert!(discard().is_err(), "It's still open");
    team.reject("alice");
    let later = alice.add("Not proposed");
    alice.pull().await;

    let backups = alice.backups().len();
    discard().unwrap();
    assert_eq!(alice.backup_kinds()[0], "pre_discard");
    assert_eq!(alice.backups().len(), backups + 1);
    assert_eq!(alice.title(&id), "Export");
    assert!(!alice.get(&added, DELETED_AT).is_null());
    assert!(alice.get(&later, DELETED_AT).is_null());
    assert_eq!((alice.status().to_push, alice.proposal_state()), (1, None));
    assert!(discard().is_err());
    alice.pull().await;
    assert_eq!(alice.proposal_state(), None);
}

#[tokio::test]
async fn an_undone_change_leaves_the_proposal() {
    let team = team(true);
    let (alice, _bob, id) = sharing(&team).await;
    alice.set(&id, "title = 'New'");
    alice.propose().await;
    alice.set(&id, "title = 'Export'");
    assert_eq!(alice.status().to_push, 1);
    assert_eq!(alice.propose().await, 0);
    assert!(team.proposed("alice").is_empty());
    assert_eq!((alice.status().to_push, alice.status().in_review), (0, 0));
}

#[tokio::test]
async fn the_changes_of_a_reviewer_are_merged_by_the_next_push() {
    let team = team(true);
    let (alice, _bob, id) = sharing(&team).await;
    let path = alice.path(&id);
    alice.set(&id, "title = 'New'");
    alice.propose().await;
    let reviewed = team.proposed("alice")[&path].replace("\"urgent\": false", "\"urgent\": true");
    team.amend("alice", &path, &reviewed);
    alice.pull().await;
    assert_eq!(alice.get(&id, "urgent"), json!(false), "Only by a push");

    alice.set(&id, "day = '2027-01-01'");
    assert_eq!(alice.propose().await, 1);
    let proposed = parse(&path, &team.proposed("alice")[&path])
        .fields()
        .unwrap();
    assert_eq!(
        (&proposed["title"], &proposed["urgent"]),
        (&json!("New"), &json!(true))
    );
    assert_eq!(proposed["day"], json!("2027-01-01"));
    assert_eq!(alice.get(&id, "urgent"), json!(true));

    // A different value than one changed here since is asked, and stays so after a pull
    let reviewed = team.proposed("alice")[&path].replace("\"New\"", "\"Reviewed\"");
    team.amend("alice", &path, &reviewed);
    alice.set(&id, "title = 'Newer'");
    for _ in 0..2 {
        let outcome = alice.try_push(PublishMode::Propose).await.unwrap();
        assert_eq!(outcome, PushOutcome::Conflicts { count: 1 });
        alice.pull().await;
        assert_eq!(alice.conflicts()[0].conflict.team, json!("Reviewed"));
    }
    alice.resolve(&id, "title", Side::Team);
    let outcome = alice.try_push(PublishMode::Propose).await.unwrap();
    assert_eq!(outcome, PushOutcome::NothingToPush);
    assert_eq!(alice.title(&id), "Reviewed");

    // An incorrect one isn't replaced
    team.amend("alice", &path, "{");
    alice.set(&id, "title = 'Newest'");
    let error = alice.try_push(PublishMode::Propose).await.unwrap_err();
    assert!(
        matches!(error, TodaiError::InvalidTeamFile { .. }),
        "{error:?}"
    );
    assert_eq!(team.proposed("alice")[&path], "{");
}

#[tokio::test]
async fn a_team_that_waits_to_be_accepted_stays_proposed() {
    let team = MemoryTeam::new(true);
    let alice = computer(&team, "alice");
    let text = FILES[7].1.to_string();
    alice.add("Export");
    assert_eq!(alice.status().to_push, 3, "With the team and her own file");
    assert_eq!(alice.propose().await, 3);
    alice.add("Another one");
    assert_eq!(alice.propose().await, 4);
    team.accept("alice");
    alice.pull().await;
    assert_eq!(team.contents()[TEAM_PATH], text);
    assert_eq!(alice.status().to_push, 0);
}

#[tokio::test]
async fn an_edit_during_a_request_is_not_lost() {
    for request in ["list", "read"] {
        let team = team(false);
        let (alice, bob, id) = sharing(&team).await;
        bob.set(&id, "urgent = 1");
        bob.push().await;
        let (state, edited) = (alice.state.clone(), id.clone());
        alice.storage.during(request, move |_| {
            update(&state, &edited, "title = 'Meanwhile'")
        });
        alice.pull().await;
        assert_eq!(alice.title(&id), "Meanwhile");
        assert_eq!(alice.get(&id, "urgent"), json!(true));
        assert_eq!(alice.status().to_push, 1);
    }

    // While publishing: it's still to push
    let team = team(false);
    let (alice, bob, id) = sharing(&team).await;
    alice.set(&id, "title = 'New'");
    let (state, edited) = (alice.state.clone(), id.clone());
    alice.storage.during("publish", move |_| {
        update(&state, &edited, "title = 'Meanwhile'")
    });
    alice.push().await;
    assert_eq!(
        (alice.title(&id), alice.status().to_push),
        ("Meanwhile".into(), 1)
    );
    bob.pull().await;
    assert_eq!(bob.title(&id), "New");
}

#[tokio::test]
async fn a_change_of_workspace_link_or_account_during_a_request_drops_its_result() {
    type Change = fn(&AppState, &str, &str);
    type IsExpected = fn(&TodaiError) -> bool;
    let switch: Change = |state, _, other| {
        workspaces::set_active(&state.app_db(), other, NOW).unwrap();
    };
    let unlink: Change = |state, workspace, _| {
        links::remove(&state.app_db(), workspace).unwrap();
    };
    let sign_in: Change = |state, workspace, _| {
        workspaces::set_github_login(&state.app_db(), workspace, Some("hubot")).unwrap();
    };
    let sign_out: Change = |state, workspace, _| {
        workspaces::set_github_login(&state.app_db(), workspace, None).unwrap();
    };
    let not_in_use: IsExpected = |error| matches!(error, TodaiError::LinkNotInUse);
    let other_account: IsExpected = |error| {
        matches!(error, TodaiError::OtherAccount { linked, connected }
            if (linked.as_str(), connected.as_str()) == ("alice", "hubot"))
    };
    let no_account: IsExpected = |error| matches!(error, TodaiError::AccountNeeded);
    for (change, is_expected) in [
        (switch, not_in_use),
        (unlink, not_in_use),
        (sign_in, other_account),
        (sign_out, no_account),
    ] {
        for request in ["proposal", "list", "read"] {
            let team = team(false);
            let (alice, bob, id) = sharing(&team).await;
            bob.set(&id, "title = 'New'");
            bob.push().await;
            let (state, workspace, other) = (
                alice.state.clone(),
                alice.link.workspace_id.clone(),
                alice.other_workspace.clone(),
            );
            let linked = links::get(&state.app_db(), &workspace).unwrap();
            alice
                .storage
                .during(request, move |_| change(&state, &workspace, &other));
            let error = alice.try_pull().await.unwrap_err();
            assert!(is_expected(&error), "{error:?}");
            assert_eq!(alice.title(&id), "Export");

            // Refused until it's back
            alice.storage.take_requests();
            assert!(alice.try_push(PublishMode::Merge).await.is_err());
            assert!(alice.storage.take_requests().is_empty());
            {
                let app_db = alice.state.app_db();
                let workspace = &alice.link.workspace_id;
                workspaces::set_active(&app_db, workspace, NOW).unwrap();
                workspaces::set_github_login(&app_db, workspace, Some("alice")).unwrap();
                links::replace(&app_db, &linked).unwrap();
            }
            alice.pull().await;
            assert_eq!(alice.title(&id), "New");
        }
    }
}

#[tokio::test]
async fn an_account_change_alone_is_nothing_to_push() {
    let team = team(false);
    let (mut alice, _bob, _id) = sharing(&team).await;
    alice.change_member(|member| member.login = "alice2".try_into().unwrap());
    assert_eq!(alice.push().await, 1, "Only the new member file");
}

#[tokio::test]
async fn nothing_private_is_ever_sent() {
    let team = team(true);
    let (alice, _bob, id) = sharing(&team).await;
    store::save(
        &alice.state.db().unwrap(),
        &parse(TICKET_PATH, FILES[4].1),
        &alice.link.member.login,
    )
    .unwrap();
    alice.execute(
        "INSERT INTO notes (day, content, created_at, updated_at) VALUES ('2026-12-21', 'secret note', 0, 0);
         INSERT INTO notes (day, content, shared, created_at, updated_at)
         VALUES ('2026-12-22', 'A shared note', 1, 0, 0);
         UPDATE ticket_links SET snapshot = '\"secret status\"', fetched_at = 5, current_url = 'https://secret.example/';
         INSERT INTO notion_done_rules
         (data_source_id, database_title, property_id, property_name, property_kind, done_options, updated_at)
         VALUES ('secret', 'secret', 'secret', 'secret', 'status', '[]', 0);",
    );
    alice.set(&id, "title = 'New'");
    alice.propose().await;
    alice.push().await;
    let requests = alice.storage.take_requests();
    assert!(requests
        .iter()
        .any(|request| request.contains("hello-world/pull/42")));
    let workspace = alice.dir.path().to_string_lossy().to_string();
    for private in [
        "secret",
        "snapshot",
        "2026-12-21\\\": {",
        workspace.as_str(),
        &alice.link.workspace_id,
    ] {
        assert!(
            requests.iter().all(|request| !request.contains(private)),
            "{private}"
        );
    }
    let shared = |request: &String| request.contains("A shared note");
    assert!(requests.iter().any(shared));
}

/// Of a user of the app, on their computers.
impl Computer {
    /// Writes the note of `day` as the app does.
    fn write(&self, day: &str, content: &str) {
        let db = self.state.db().unwrap();
        db.execute(
            "INSERT INTO notes (day, content, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)
             ON CONFLICT (day) DO UPDATE SET content = excluded.content, updated_at = updated_at + 1",
            params![day, content, NOW],
        )
        .unwrap();
    }

    fn share(&self, day: &str, shared: bool) {
        let db = self.state.db().unwrap();
        db.execute(
            "UPDATE notes SET shared = ?2 WHERE day = ?1",
            params![day, shared],
        )
        .unwrap();
    }

    /// The user's notes: their day, their text, and whether they're shared.
    fn notes(&self) -> Vec<(String, String, bool)> {
        self.rows("SELECT day, content, shared FROM notes ORDER BY day")
    }

    /// Those of teammates: their author, their day, and their text.
    fn team_notes(&self) -> Vec<(String, String, String)> {
        self.rows("SELECT author, day, content FROM team_notes ORDER BY author, day")
    }

    fn rows<T: rusqlite::types::FromSql>(&self, sql: &str) -> Vec<(String, String, T)> {
        let db = self.state.db().unwrap();
        let mut statement = db.prepare(sql).unwrap();
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)));
        rows.unwrap().map(std::result::Result::unwrap).collect()
    }

    fn is_published(&self, day: &str) -> bool {
        let day = day.to_string().try_into().unwrap();
        is_note_published(&self.state.db().unwrap(), &self.link, &day).unwrap()
    }
}

fn note<T>(day: &str, content: &str, other: T) -> (String, String, T) {
    (day.into(), content.into(), other)
}

const DAY: &str = "2026-12-21";
const NEXT_DAY: &str = "2026-12-22";
const NOTES: &str = "notes/alice/2026-12.json";

/// Two computers of Alice, having the same shared note.
async fn two_computers(team: &MemoryTeam) -> (Computer, Computer) {
    let (desk, laptop) = (computer(team, "alice"), computer(team, "alice"));
    desk.write(DAY, "Text");
    desk.share(DAY, true);
    desk.push().await;
    laptop.pull().await;
    assert_eq!(laptop.notes(), [note(DAY, "Text", true)]);
    (desk, laptop)
}

#[tokio::test]
async fn a_note_is_published_once_shared() {
    let team = team(false);
    let (alice, bob, _id) = sharing(&team).await;
    alice.write(DAY, "Text");
    alice.write(NEXT_DAY, "Private");
    assert_eq!(alice.status().to_push, 0);
    alice.share(DAY, true);
    assert_eq!(alice.status().to_push, 1);
    assert!(!alice.is_published(DAY));
    assert_eq!(alice.push().await, 1);
    assert!(alice.is_published(DAY) && !alice.is_published(NEXT_DAY));
    assert!(!team.contents()[NOTES].contains("Private"));

    bob.write(DAY, "Bob's own");
    let pulled = bob.pull().await;
    assert_eq!((pulled.changed, pulled.conflicts), (1, 0));
    assert_eq!(
        bob.team_notes(),
        [("alice".into(), DAY.into(), "Text".into())]
    );
    assert_eq!(bob.notes(), [note(DAY, "Bob's own", false)]);
}

#[tokio::test]
async fn a_note_not_shared_anymore_is_removed_from_the_team() {
    let team = team(false);
    let (alice, bob, _id) = sharing(&team).await;
    for (day, content) in [(DAY, "Text"), (NEXT_DAY, "More"), ("2026-11-30", "Before")] {
        alice.write(day, content);
        alice.share(day, true);
    }
    assert_eq!(alice.push().await, 2);
    bob.pull().await;
    assert_eq!(bob.team_notes().len(), 3);

    // One of the month, then the last one, deleted instead
    alice.share(DAY, false);
    assert!(alice.is_published(DAY), "Until the push");
    assert_eq!(alice.push().await, 1);
    assert!(!alice.is_published(DAY));
    assert_eq!(alice.notes()[1], note(DAY, "Text", false));
    bob.pull().await;
    assert_eq!(bob.team_notes().len(), 2);
    alice.execute("DELETE FROM notes WHERE day = '2026-12-22'");
    assert_eq!(alice.push().await, 1);
    assert!(team.contents()[NOTES].contains("\"notes\": {}"));
    assert_eq!(alice.status().to_push, 0);
    bob.pull().await;
    assert_eq!(
        bob.team_notes(),
        [("alice".into(), "2026-11-30".into(), "Before".into())]
    );
}

#[tokio::test]
async fn notes_are_only_written_in_the_folder_of_the_user() {
    let team = team(true);
    let (alice, bob, _id) = sharing(&team).await;
    alice.write(DAY, "Text");
    alice.share(DAY, true);
    alice.push().await;
    bob.pull().await;
    let before = team.contents()[NOTES].clone();

    // Whatever happens to those of Alice in Bob's workspace
    bob.execute("UPDATE team_notes SET content = 'Changed'");
    bob.write(DAY, "Mine");
    bob.share(DAY, true);
    assert_eq!(bob.push().await, 2, "With their member file");
    bob.execute("DELETE FROM team_notes");
    assert_eq!(bob.status().to_push, 0);
    assert_eq!(team.contents()[NOTES], before);
    assert!(team.contents()["notes/bob/2026-12.json"].contains("Mine"));

    // Removed by hand
    team.delete(NOTES);
    alice.pull().await;
    assert_eq!(alice.notes(), [note(DAY, "Text", true)]);
    assert_eq!(alice.status().to_push, 1, "To publish again");
}

#[tokio::test]
async fn a_teammates_notes_go_with_their_file() {
    let team = team(false);
    let (alice, bob, _id) = sharing(&team).await;
    alice.write(DAY, "Text");
    alice.share(DAY, true);
    alice.push().await;
    bob.pull().await;
    let backups = bob.backups().len();
    team.delete(NOTES);
    bob.pull().await;
    assert_eq!(bob.team_notes(), []);
    assert_eq!(bob.backups().len(), backups, "Nothing of Bob's changed");
}

#[tokio::test]
async fn notes_of_different_days_are_merged_between_two_computers() {
    let team = team(false);
    let (desk, laptop) = two_computers(&team).await;
    desk.write(NEXT_DAY, "At the desk");
    desk.share(NEXT_DAY, true);
    laptop.write("2026-12-23", "On the laptop");
    laptop.share("2026-12-23", true);
    desk.push().await;
    laptop.push().await;
    desk.pull().await;
    assert_eq!(desk.notes().len(), 3);
    assert_eq!(desk.notes(), laptop.notes());
}

#[tokio::test]
async fn a_note_not_shared_anymore_stays_on_the_other_computer() {
    let team = team(false);
    let (desk, laptop) = two_computers(&team).await;
    laptop.write(DAY, "Edited since");
    desk.share(DAY, false);
    desk.push().await;
    let pulled = laptop.pull().await;
    assert_eq!(pulled.conflicts, 0);
    assert_eq!(laptop.notes(), [note(DAY, "Edited since", false)]);
    assert_eq!(laptop.status().to_push, 0);
    assert_eq!(laptop.team_notes(), [], "The user's are never a teammate's");

    // Shared again from there: both texts are different by now
    laptop.share(DAY, true);
    laptop.push().await;
    assert_eq!(desk.pull().await.conflicts, 1);
    assert_eq!(desk.notes()[0].1, "Text");
}

#[tokio::test]
async fn different_texts_for_the_same_day_are_asked() {
    for side in [Side::Local, Side::Team] {
        let team = team(false);
        let (desk, laptop) = two_computers(&team).await;
        desk.write(DAY, "At the desk");
        laptop.write(DAY, "On the laptop");
        desk.push().await;
        assert_eq!(laptop.pull().await.conflicts, 1);
        assert_eq!(laptop.notes(), [note(DAY, "On the laptop", true)]);
        let described = describe_conflicts(&laptop.state, &laptop.link)
            .unwrap()
            .remove(0);
        assert_eq!((described.kind, described.name.as_str()), ("note", DAY));
        let conflict = described.conflict;
        assert_eq!(
            [conflict.base, conflict.local, conflict.team],
            ["Text", "On the laptop", "At the desk"].map(|text| json!(text))
        );

        resolve(&laptop.state, &laptop.link, NOTES, DAY, side).unwrap();
        assert_eq!(laptop.conflicts(), []);
        let (kept, to_push) = match side {
            Side::Local => ("On the laptop", 1),
            Side::Team => ("At the desk", 0),
        };
        assert_eq!(laptop.notes(), [note(DAY, kept, true)]);
        assert_eq!(laptop.status().to_push, to_push);
    }
}

#[tokio::test]
async fn a_private_note_is_never_replaced_by_the_one_of_another_computer() {
    for text in ["Text", "Other"] {
        let team = team(false);
        let (desk, laptop) = (computer(&team, "alice"), computer(&team, "alice"));
        laptop.write(DAY, text);
        desk.write(DAY, "Text");
        desk.share(DAY, true);
        desk.push().await;
        let is_different = text != "Text";
        assert_eq!(laptop.pull().await.conflicts, usize::from(is_different));
        assert_eq!(laptop.notes(), [note(DAY, text, true)]);

        // Kept private instead of picking one
        if is_different {
            laptop.share(DAY, false);
            assert_eq!(laptop.conflicts(), []);
            assert_eq!(laptop.pull().await.conflicts, 0);
            assert_eq!(laptop.push().await, 1);
            assert_eq!(laptop.notes(), [note(DAY, text, false)]);
        }
    }
}

#[tokio::test]
async fn a_note_waits_in_the_proposal() {
    let team = team(true);
    let (alice, bob, _id) = sharing(&team).await;
    alice.write(DAY, "Text");
    alice.share(DAY, true);
    alice.propose().await;
    assert!(alice.is_published(DAY), "Teammates can read it there");
    assert_eq!((alice.status().to_push, alice.status().in_review), (0, 1));

    // Not shared anymore before it's accepted
    alice.share(DAY, false);
    assert_eq!(alice.status().to_push, 1);
    team.accept("alice");
    alice.pull().await;
    assert_eq!(alice.notes(), [note(DAY, "Text", false)]);
    assert_eq!(alice.push().await, 1);
    bob.pull().await;
    assert_eq!(bob.team_notes(), []);

    alice.share(DAY, true);
    alice.propose().await;
    alice.share(DAY, false);
    assert_eq!(alice.propose().await, 0);
    assert!(!alice.is_published(DAY));
}

#[tokio::test]
async fn discarding_a_rejected_proposal_deletes_no_note() {
    let team = team(true);
    let (alice, _bob, _id) = sharing(&team).await;
    for day in [DAY, NEXT_DAY] {
        alice.write(day, "Text");
        alice.share(day, true);
    }
    alice.push().await;
    alice.write(DAY, "Edited");
    alice.share(NEXT_DAY, false);
    alice.write("2026-12-23", "New");
    alice.share("2026-12-23", true);
    alice.write("2027-01-01", "New year");
    alice.share("2027-01-01", true);
    alice.propose().await;
    team.reject("alice");
    alice.pull().await;
    discard_closed_proposal(&alice.state, &alice.link).unwrap();
    assert_eq!(
        alice.notes(),
        [
            note(DAY, "Text", true),
            note(NEXT_DAY, "Text", false),
            note("2026-12-23", "New", false),
            note("2027-01-01", "New year", false),
        ]
    );
    assert_eq!(alice.status().to_push, 1, "Still to remove from the team");
}

#[tokio::test]
async fn what_reviewers_change_of_a_note_is_merged() {
    let team = team(true);
    let (alice, bob, _id) = sharing(&team).await;
    bob.write(DAY, "Bob's");
    bob.share(DAY, true);
    bob.push().await;
    alice.write(DAY, "Tetx");
    alice.share(DAY, true);
    alice.propose().await;
    let reviewed = team.proposed("alice")[NOTES].replace("Tetx", "Text");
    team.amend("alice", NOTES, &reviewed);
    // Not Alice's to change
    let theirs = "notes/bob/2026-12.json";
    team.amend(
        "alice",
        theirs,
        &team.contents()[theirs].replace("Bob's", "Changed"),
    );
    alice.try_push(PublishMode::Propose).await.unwrap();
    assert_eq!(alice.notes(), [note(DAY, "Text", true)]);
    assert_eq!(
        alice.team_notes(),
        [("bob".into(), DAY.into(), "Bob's".into())]
    );
}

#[tokio::test]
async fn only_one_synchronization_runs_at_a_time() {
    let team = team(false);
    let alice = computer(&team, "alice");
    let synchronizing = alice.state.synchronizing().await;
    let waiting = tokio::time::timeout(Duration::from_millis(20), alice.try_pull());
    assert!(waiting.await.is_err());
    assert!(alice.storage.take_requests().is_empty());
    drop(synchronizing);
    alice.pull().await;
}

#[test]
fn records_of_another_link_are_ignored() {
    let db = database::open_test_database(&database::WORKSPACE);
    let mut records = Records {
        pulled_at: Some(5),
        ..Records::default()
    };
    let file = FileRecord {
        base: Some("{}".into()),
        revision: Some("r1".into()),
        proposed: Some("[]".into()),
        error: Some("Why".into()),
    };
    records.files.insert(TEAM_PATH.into(), file);
    records.conflicts.push(ConflictRecord {
        path: TICKET_PATH.into(),
        conflict: Conflict {
            field: "day".into(),
            base: Value::Null,
            local: json!("2027-01-01"),
            team: json!("2027-01-02"),
        },
        team_author: None,
    });
    records.proposal = Some(ProposalRecord {
        state: ProposalState::Closed,
        url: "memory://alice".into(),
        is_outdated: true,
    });
    for _ in 0..2 {
        records.save(&db, "a").unwrap();
    }
    assert_eq!(Records::load(&db, "a").unwrap(), records);
    assert_eq!(Records::load(&db, "b").unwrap(), Records::default());
    Records::default().save(&db, "b").unwrap();
    assert_eq!(Records::load(&db, "a").unwrap(), records);
}

/// Tauri's commands must be.
#[test]
fn synchronizing_can_be_awaited_from_any_thread() {
    fn check(_: impl Future + Send) {}
    let alice = computer(&team(false), "alice");
    check(pull(&alice.state, &alice.link, &alice.storage));
    check(push(
        &alice.state,
        &alice.link,
        &alice.storage,
        PublishMode::Merge,
    ));
}

/// A team folder in a GitHub repository, with only `team.json`.
fn github_team() -> FakeGitHub {
    let github = FakeGitHub::new();
    github.commit(
        &format!("{FOLDER}/{TEAM_PATH}"),
        Some(FILES[7].1.as_bytes()),
    );
    github
}

#[tokio::test]
async fn two_teammates_synchronize_through_github() {
    let github = github_team();
    exchange_changes(&github).await;
    assert_eq!(github.branches(), [BRANCH]);
}

/// See `real` to run it.
#[tokio::test]
#[ignore = "writes to a repository of github.com"]
async fn real_repository_synchronizes_two_teammates() {
    exchange_changes(&real_team()).await;
}

/// As `github_team`, on the real one.
fn real_team() -> RealGitHub {
    let github = RealGitHub::new();
    github.commit(TEAM_PATH, FILES[7].1);
    github
}

async fn exchange_changes(github: &impl TestTeam) {
    let (alice, bob, id) = sharing(github).await;
    assert_eq!(bob.items(), alice.items());

    // Two pull requests on the same ticket: the second one is merged by field, here
    alice.set(&id, "title = 'New'");
    bob.set(&id, "urgent = 1");
    alice.push().await;
    bob.push().await;
    alice.pull().await;
    assert_eq!(alice.items(), bob.items());
    assert_eq!(
        (alice.title(&id), alice.get(&id, "urgent")),
        ("New".into(), json!(true))
    );

    alice.set(&id, "title = 'Ours'");
    bob.set(&id, "title = 'Theirs'");
    bob.push().await;
    let outcome = alice.try_push(PublishMode::Merge).await.unwrap();
    assert_eq!(outcome, PushOutcome::Conflicts { count: 1 });
    alice.resolve(&id, "title", Side::Local);
    alice.push().await;
    bob.pull().await;
    assert_eq!(bob.title(&id), "Ours");
}

/// What a team does on its first day: someone shares their workspace of `count` tickets, a teammate gets it, then each
/// synchronizes one change. Prints how long each step takes, and what `usage` counts in the meantime.
async fn share_many(github: &impl TestTeam, count: usize, usage: impl Fn() -> usize) {
    let (alice, bob) = (computer(github, "alice"), computer(github, "bob"));
    let mut last = (std::time::Instant::now(), usage());
    let mut measure = |step: &str| {
        let (elapsed, used) = (last.0.elapsed(), usage() - last.1);
        println!("{step}: {:.1} s, {used} requests", elapsed.as_secs_f32());
        last = (std::time::Instant::now(), usage());
    };
    alice.execute("BEGIN");
    let description = "Compare the providers, then **write down** what was decided. ".repeat(8);
    let ids: Vec<String> = (0..count)
        .map(|i| alice.add(&format!("Ticket {i}")))
        .collect();
    alice.execute(&format!("UPDATE tickets SET description = '{description}'"));
    alice.execute("COMMIT");
    measure("Preparation");
    // With the member
    assert_eq!(alice.push().await, count + 1);
    measure("First push");
    bob.pull().await;
    measure("First pull");
    assert!(alice.items() == bob.items());
    bob.set(&ids[count / 2], "title = 'New'");
    bob.push().await;
    measure("Push of one change");
    alice.pull().await;
    measure("Pull of one change");
    alice.pull().await;
    measure("Pull of nothing");
    assert!(alice.items() == bob.items());
}

#[tokio::test]
async fn a_large_workspace_takes_few_requests() {
    let github = github_team();
    share_many(&github, 2_000, || github.requests().len()).await;
    let trees = github.changes();
    let trees = trees.iter().filter(|change| change.ends_with("/git/trees"));
    // The first push in groups of 200 files, the second one at once
    assert_eq!(trees.count(), 11 + 1);
}

/// See `real` to run it.
#[tokio::test]
#[ignore = "writes to a repository of github.com"]
async fn real_repository_shares_a_large_workspace() {
    share_many(&real_team(), 2_000, || 0).await;
}

/// See `real` to run it.
#[tokio::test]
#[ignore = "writes to a repository of github.com"]
async fn real_repository_takes_no_title_for_a_mention() {
    let github = real_team();
    let (alice, _bob, id) = sharing(&github).await;
    alice.set(&id, "title = 'Ask @octocat, fixes #1, see github/docs#1'");
    alice.propose().await;
    let body = github.pull("alice")["body"].as_str().unwrap().to_string();
    assert!(body.contains("octocat"), "{body}");
    // As the description, then as the message of a commit, where nothing is code
    for text in [body.clone(), body.replace('`', "")] {
        let html = github.render(&text);
        assert!(html.contains("octocat"), "{html}");
        assert!(!html.contains("<a "), "{html}");
    }
    // Else, it proves nothing
    assert!(github.render("Ask @octocat").contains("<a "));
}

#[tokio::test]
async fn a_teammate_merges_first_on_github() {
    let github = github_team();
    let (alice, bob, id) = sharing(&github).await;
    alice.set(&id, "title = 'New'");
    let path = format!("{FOLDER}/{}", bob.path(&id));
    let theirs = github.files(BRANCH)[&path].replace("\"urgent\": false", "\"urgent\": true");
    // Between the commit of todai and the merge
    github.during("PUT", move |github| {
        github.commit(&path, Some(theirs.as_bytes()))
    });
    let before = github.pulls().len();
    assert_eq!(alice.push().await, 1);
    bob.pull().await;
    for computer in [&alice, &bob] {
        assert_eq!(computer.title(&id), "New");
        assert_eq!(computer.get(&id, "urgent"), json!(true));
    }
    assert_eq!(
        github.pulls().len(),
        before + 1,
        "The same pull request, updated"
    );
}

#[tokio::test]
async fn a_review_on_github() {
    let github = github_team();
    let (alice, bob, id) = sharing(&github).await;
    let path = alice.path(&id);
    let proposed = || github.files(&own_branch("alice"))[&format!("{FOLDER}/{path}")].clone();
    alice.set(&id, "title = 'Ask @octocat', description = 'secret text'");
    alice.propose().await;
    let (title, description) = github.pulls().pop().unwrap();
    assert_eq!(title, "todai: 1 changed item");
    let expected = "- Edited ticket: `Ask @\u{2060}octocat` (";
    assert!(description.contains(expected), "{description}");
    assert!(!description.contains("secret"));

    // The reviewer changes it, then alice does
    let reviewed = proposed().replace("\"urgent\": false", "\"urgent\": true");
    github.amend("alice", &path, &reviewed);
    alice.set(&id, "day = '2027-01-01'");
    alice.propose().await;
    let fields = parse(&path, &proposed()).fields().unwrap();
    assert_eq!(
        (&fields["urgent"], &fields["day"]),
        (&json!(true), &json!("2027-01-01"))
    );

    // The reviewer goes back to what the team had
    let undone = proposed().replace("Ask @octocat", "Export");
    github.amend("alice", &path, &undone);
    alice.add("Another one");
    alice.propose().await;
    assert_eq!(alice.title(&id), "Export");

    github.accept("alice");
    alice.pull().await;
    bob.pull().await;
    assert_eq!(alice.items(), bob.items());
    assert_eq!((alice.status().to_push, alice.proposal_state()), (0, None));

    // Then a rejected one, discarded
    alice.set(&id, "title = 'Rejected'");
    alice.propose().await;
    github.reject("alice");
    alice.pull().await;
    assert_eq!(alice.proposal_state(), Some(ProposalState::Closed));
    discard_closed_proposal(&alice.state, &alice.link).unwrap();
    assert_eq!(alice.items(), bob.items());
}

#[tokio::test]
async fn an_undone_change_closes_its_pull_request() {
    let github = github_team();
    let (alice, _bob, id) = sharing(&github).await;
    alice.set(&id, "title = 'New'");
    alice.propose().await;
    alice.set(&id, "title = 'Export'");
    let outcome = alice.try_push(PublishMode::Propose).await.unwrap();
    assert_eq!(outcome, PushOutcome::Merged { files: 0 });
    alice.pull().await;
    assert_eq!((alice.status().to_push, alice.proposal_state()), (0, None));
}

/// A chantier of `PAGE` to add to a workspace: its ID, its name, its notes and its creation date.
type NewChantier<'a> = (&'a str, &'a str, Option<&'a str>, i64);

/// The IDs of two chantiers, in order.
const FIRST: &str = "0194a0c0-0000-7000-8000-00000000000a";
const SECOND: &str = "0194a0c0-0000-7000-8000-00000000000b";

/// For chantiers from Notion.
impl Computer {
    fn add_chantier(&self, (id, name, notes, created_at): NewChantier) {
        let db = self.state.db().unwrap();
        db.execute(
            "INSERT INTO chantiers (id, name, description, notion_page_id, color, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 0, ?5, ?5)",
            params![id, name, notes, PAGE, created_at],
        )
        .unwrap();
    }

    fn change_chantier(&self, id: &str, changes: &str) {
        self.execute(&format!(
            "UPDATE chantiers SET {changes}, updated_at = updated_at + 1, updated_by = NULL WHERE id = '{id}'"
        ));
    }

    /// Adds a ticket to a chantier, returning its ID.
    fn add_to(&self, chantier: &str) -> String {
        let id = self.add("Of the chantier");
        self.set(&id, &format!("chantier_id = '{chantier}'"));
        id
    }

    /// The chantiers that aren't deleted.
    fn chantiers(&self) -> Vec<String> {
        let chantiers = self.items().into_iter().filter_map(|item| match item {
            TeamFile::Chantier(chantier) if chantier.deleted_at.is_none() => Some(chantier.id),
            _ => None,
        });
        chantiers.map(String::from).collect()
    }
}

#[tokio::test]
async fn two_imports_of_the_same_page_are_one_chantier() {
    let team = team(false);
    let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
    let created_at = "2026-12-01T09:30:00Z".parse().unwrap();
    let id = ItemId::of_notion_page(&PAGE.try_into().unwrap(), created_at).unwrap();
    // Bob read the page after its title changed.
    alice.add_chantier((id.as_str(), "Export", None, NOW));
    bob.add_chantier((id.as_str(), "New export", Some("By Bob"), NOW + 60));
    let ticket = bob.add_to(id.as_str());
    alice.push().await;
    assert_eq!(bob.pull().await.conflicts, 0);
    bob.push().await;
    assert_eq!(alice.pull().await.conflicts, 0);

    let files = team.contents().into_keys();
    assert_eq!(
        files.filter(|path| path.starts_with("chantiers/")).count(),
        1
    );
    assert_eq!(alice.items(), bob.items());
    assert_eq!(alice.get(id.as_str(), "name"), json!("New export"));
    assert_eq!(alice.get(id.as_str(), "description"), json!("By Bob"));
    assert_eq!(alice.get(&ticket, "chantierId"), json!(id));
    assert_eq!((alice.status().to_push, bob.status().to_push), (0, 0));
}

#[tokio::test]
async fn a_linked_chantier_and_an_imported_one_are_merged() {
    // Whoever has the oldest one, and by ID when they're as old
    for (linked_at, imported_at, kept) in [
        (NOW - 60, NOW, FIRST),
        (NOW, NOW - 60, SECOND),
        (NOW, NOW, FIRST),
    ] {
        let team = team(false);
        let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
        alice.add_chantier((FIRST, "Export", Some("Linked"), linked_at));
        bob.add_chantier((SECOND, "Export", Some("Imported"), imported_at));
        let tickets = [alice.add_to(FIRST), bob.add_to(SECOND)];
        bob.push().await;
        assert_eq!(alice.pull().await.conflicts, 0);
        assert_eq!(alice.chantiers(), [kept]);
        assert!(alice.backup_kinds().contains(&"pre_pull".to_string()));
        alice.push().await;
        assert_eq!(bob.pull().await.conflicts, 0);

        let notes = if kept == FIRST {
            "Linked\n\nImported"
        } else {
            "Imported\n\nLinked"
        };
        for computer in [&alice, &bob] {
            assert_eq!(computer.chantiers(), [kept]);
            assert_eq!(computer.get(kept, "description"), json!(notes));
            for ticket in &tickets {
                assert_eq!(computer.get(ticket, "chantierId"), json!(kept));
            }
            assert_eq!(computer.status().to_push, 0);
        }
    }
}

/// Two members having the same two chantiers of a page, before either knew: both were proposed, then accepted.
async fn duplicated() -> (MemoryTeam, Computer, Computer) {
    let team = team(false);
    let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
    for (id, notes) in [(FIRST, "First"), (SECOND, "Second")] {
        let carol = computer(&team, "carol");
        carol.add_chantier((id, "Export", Some(notes), NOW));
        let file = carol.ticket(id);
        team.write(&file.path().to_string(), &file.to_text().unwrap());
    }
    (team, alice, bob)
}

#[tokio::test]
async fn every_computer_merges_duplicates_the_same_way() {
    let (_team, alice, bob) = duplicated().await;
    for computer in [&alice, &bob] {
        assert_eq!(computer.pull().await.conflicts, 0);
        assert_eq!(computer.chantiers(), [FIRST]);
    }
    alice.push().await;
    // Bob did the same, without knowing.
    assert_eq!(bob.pull().await.conflicts, 0);
    assert_eq!(bob.status().to_push, 1, "Only his own member file");
    assert_eq!(bob.get(FIRST, "description"), json!("First\n\nSecond"));
    assert_eq!(bob.pull().await.changed, 0);
}

#[tokio::test]
async fn a_late_ticket_of_a_duplicate_goes_to_the_chantier_that_stays() {
    let (team, alice, bob) = duplicated().await;
    alice.pull().await;
    alice.push().await;
    // From before Bob's last pull
    let late = bob.add_to(SECOND);
    let file = bob.ticket(&late);
    team.write(&file.path().to_string(), &file.to_text().unwrap());
    assert_eq!(alice.pull().await.conflicts, 0);
    assert_eq!(alice.get(&late, "chantierId"), json!(FIRST));

    // Those of a deleted chantier stay as they are if there's no other one for its page.
    alice.change_chantier(FIRST, "deleted_at = 1");
    let orphan = alice.add_to(SECOND);
    alice.pull().await;
    assert_eq!(alice.get(&orphan, "chantierId"), json!(SECOND));
}

#[tokio::test]
async fn a_duplicate_changed_since_it_was_merged_is_not_asked() {
    let (_team, alice, bob) = duplicated().await;
    alice.pull().await;
    alice.push().await;
    bob.add_chantier((SECOND, "Export", Some("Second, and more"), NOW));
    let pulled = bob.pull().await;
    assert_eq!((pulled.conflicts, bob.chantiers()), (0, vec![FIRST.into()]));
    let notes = json!("First\n\nSecond\n\nSecond, and more");
    assert_eq!(bob.get(FIRST, "description"), notes);
}

#[tokio::test]
async fn a_chantier_with_a_duplicate_keeps_its_tickets_synced() {
    let team = team(false);
    let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
    alice.add_chantier((FIRST, "Export", None, NOW));
    bob.add_chantier((SECOND, "Export", None, NOW));
    bob.change_chantier(SECOND, "sync_tickets = 1");
    bob.push().await;
    alice.pull().await;
    assert_eq!(alice.chantiers(), [FIRST]);
    assert_eq!(alice.get(FIRST, "syncTickets"), json!(true));
}

#[tokio::test]
async fn a_chantier_added_by_a_sprint_is_the_one_of_a_member_who_has_it() {
    for (ours, theirs, is_from_sprint) in [(1, 1, true), (1, 0, false), (0, 1, false)] {
        let team = team(false);
        let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
        alice.add_chantier((FIRST, "Export", None, NOW));
        alice.change_chantier(FIRST, &format!("from_sprint = {ours}"));
        bob.add_chantier((SECOND, "Export", None, NOW));
        bob.change_chantier(SECOND, &format!("from_sprint = {theirs}"));
        bob.push().await;
        alice.pull().await;
        assert_eq!(alice.chantiers(), [FIRST]);
        assert_eq!(alice.get(FIRST, "fromSprint"), json!(is_from_sprint));
    }
}

/// For the chantiers that the user dismissed.
impl Computer {
    /// Adds a chantier for the tickets of a sprint, with one, whose ID is returned.
    fn add_dismissed(&self) -> String {
        self.add_chantier((FIRST, "Unwanted", None, NOW));
        self.change_chantier(FIRST, "from_sprint = 1");
        self.dismiss(true);
        self.add_to(FIRST)
    }

    fn dismiss(&self, dismissed: bool) {
        let at = if dismissed { "5" } else { "NULL" };
        self.execute(&format!(
            "UPDATE chantiers SET dismissed_at = {at} WHERE id = '{FIRST}'"
        ));
    }

    fn is_dismissed(&self) -> bool {
        let query = "SELECT dismissed_at IS NOT NULL FROM chantiers";
        let db = self.state.db().unwrap();
        db.query_row(query, [], |row| row.get(0)).unwrap()
    }
}

#[tokio::test]
async fn a_dismissed_chantier_is_never_sent() {
    for has_proposals in [false, true] {
        let team = team(has_proposals);
        let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
        let ticket = alice.add_dismissed();
        let preview = preview(&alice.state, &alice.link).unwrap();
        assert!(preview.iter().all(|it| !it.path.starts_with("chantiers/")));
        assert_eq!(alice.status().to_push, preview.len());
        if has_proposals {
            alice.propose().await;
        }
        alice.push().await;
        assert_eq!(alice.status().to_push, 0);
        let requests = alice.storage.take_requests();
        assert!(!requests.is_empty());
        assert!(requests.iter().all(|it| !it.contains("Unwanted")));

        // Its ticket is, and still tells its chantier
        bob.pull().await;
        assert!(bob.chantiers().is_empty());
        assert_eq!(bob.get(&ticket, "chantierId"), json!(FIRST));

        alice.dismiss(false);
        assert_eq!(alice.push().await, 1);
        bob.pull().await;
        assert_eq!(bob.chantiers(), [FIRST]);
    }
}

#[tokio::test]
async fn only_the_chantiers_of_the_lists_are_sent_the_completed_ones_included() {
    let team = team(false);
    let alice = computer(&team, "alice");
    let id = |n: u32| format!("0194a0c0-0000-7000-8000-00000000d00{n}");
    for (n, changes) in [
        (1, "name = 'Active'"),
        (2, "name = 'Completed', completed_at = 5"),
        (3, "name = 'Of a sprint', from_sprint = 1"),
        (4, "name = 'Dismissed', from_sprint = 1, dismissed_at = 5"),
        (
            5,
            "name = 'Dismissed too', from_sprint = 1, dismissed_at = 5, completed_at = 5",
        ),
        (6, "name = 'Deleted', deleted_at = 5"),
    ] {
        alice.add_chantier((&id(n), "", None, NOW));
        // Each has its own page
        alice.change_chantier(&id(n), &format!("{changes}, notion_page_id = NULL"));
    }
    alice.push().await;
    let sent: Vec<String> = team
        .contents()
        .into_keys()
        .filter(|path| path.contains("chantiers/"))
        .collect();
    let expected = [1, 2].map(|n| format!("chantiers/{}.json", id(n)));
    assert!(sent.len() == 3 && sent[..2] == expected, "{sent:?}");
}

#[tokio::test]
async fn dismissing_a_chantier_changes_nothing_for_the_team() {
    let team = team(false);
    let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
    alice.add_dismissed();
    alice.dismiss(false);
    alice.push().await;
    bob.pull().await;
    alice.dismiss(true);
    // As todai does without its tickets
    alice.change_chantier(FIRST, "name = 'Mine', deleted_at = 7");
    assert_eq!(alice.status().to_push, 0);
    let pushed = alice.try_push(PublishMode::Merge).await.unwrap();
    assert!(matches!(pushed, PushOutcome::NothingToPush), "{pushed:?}");
    bob.pull().await;
    assert_eq!(bob.get(FIRST, "name"), json!("Unwanted"));
    assert_eq!(bob.chantiers(), [FIRST]);
    alice.change_chantier(FIRST, "name = 'Unwanted', deleted_at = NULL");

    // A teammate makes it theirs: it's up to date here, but doesn't come back
    bob.change_chantier(FIRST, "from_sprint = 0, description = 'From Bob'");
    bob.push().await;
    assert_eq!(alice.pull().await.conflicts, 0);
    assert_eq!(alice.get(FIRST, "description"), json!("From Bob"));
    assert_eq!(alice.get(FIRST, "fromSprint"), json!(false));
    assert!(alice.is_dismissed());
    alice.dismiss(false);
    assert_eq!(alice.status().to_push, 0);
}

#[tokio::test]
async fn a_dismissed_chantier_leaves_the_proposal() {
    let team = team(true);
    let (alice, _bob, _) = sharing(&team).await;
    alice.add_dismissed();
    alice.dismiss(false);
    alice.propose().await;
    let has_chantier = || {
        let proposed = team.proposed("alice");
        proposed
            .iter()
            .any(|it| format!("{it:?}").contains("chantiers/"))
    };
    assert!(has_chantier());
    alice.dismiss(true);
    alice.propose().await;
    assert!(!has_chantier());
}

#[tokio::test]
async fn discarding_a_proposal_keeps_the_dismissed_chantiers() {
    let team = team(true);
    let (alice, _bob, _) = sharing(&team).await;
    let ticket = alice.add_dismissed();
    alice.dismiss(false);
    alice.propose().await;
    alice.dismiss(true);
    team.reject("alice");
    alice.pull().await;
    discard_closed_proposal(&alice.state, &alice.link).unwrap();
    assert_eq!(alice.chantiers(), [FIRST]);
    assert_ne!(alice.get(&ticket, "deletedAt"), Value::Null);
}

/// For sprints from Notion.
impl Computer {
    /// Adds a sprint of `SPRINT_PAGE`.
    fn add_sprint(&self, id: &str, goal: &str, created_at: i64) {
        self.execute(&format!(
            "INSERT INTO sprints (id, name, goal, notion_page_id, start_day, end_day, created_at, updated_at)
             VALUES ('{id}', 'Sprint 12', NULLIF('{goal}', ''), '{SPRINT_PAGE}', '2027-01-04', '2027-01-15',
                     {created_at}, {created_at})"
        ));
    }

    /// The sprints that aren't deleted.
    fn sprints(&self) -> Vec<String> {
        let sprints = self.items().into_iter().filter_map(|item| match item {
            TeamFile::Sprint(sprint) if sprint.deleted_at.is_none() => Some(sprint.id),
            _ => None,
        });
        sprints.map(String::from).collect()
    }
}

#[tokio::test]
async fn a_linked_sprint_and_a_new_one_of_the_same_page_are_merged() {
    for (linked_at, new_at, kept, goal) in [
        (NOW - 60, NOW, FIRST, "Ship it\n\nTest it"),
        (NOW, NOW - 60, SECOND, "Test it\n\nShip it"),
        (NOW, NOW, FIRST, "Ship it\n\nTest it"),
    ] {
        let team = team(false);
        let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
        alice.add_sprint(FIRST, "Ship it", linked_at);
        bob.add_sprint(SECOND, "Test it", new_at);
        let tickets = [(&alice, FIRST), (&bob, SECOND)].map(|(computer, sprint)| {
            let id = computer.add("Of the sprint");
            computer.set(&id, &format!("sprint_id = '{sprint}'"));
            id
        });
        bob.push().await;
        assert_eq!(alice.pull().await.conflicts, 0);
        alice.push().await;
        assert_eq!(bob.pull().await.conflicts, 0);
        for computer in [&alice, &bob] {
            assert_eq!(computer.sprints(), [kept]);
            assert_eq!(computer.get(kept, "goal"), json!(goal));
            for ticket in &tickets {
                assert_eq!(computer.get(ticket, "sprintId"), json!(kept));
            }
            assert_eq!(computer.status().to_push, 0);
        }
    }
}

#[tokio::test]
async fn a_sprint_with_a_duplicate_keeps_its_tickets_synced() {
    let team = team(false);
    let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
    alice.add_sprint(FIRST, "", NOW);
    bob.add_sprint(SECOND, "", NOW);
    let teams =
        json!({ "column": { "id": "tM", "name": "Teams" }, "picked": [], "withoutTeam": true });
    bob.execute(&format!(
        "UPDATE sprints SET sync_tickets = 1, teams = '{teams}'"
    ));
    bob.push().await;
    alice.pull().await;
    assert_eq!(alice.sprints(), [FIRST]);
    assert_eq!(alice.get(FIRST, "syncTickets"), json!(true));
    assert_eq!(alice.get(FIRST, "teams"), teams);
}

#[tokio::test]
async fn two_members_getting_the_same_sprint_have_one() {
    let team = team(false);
    let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
    let created_at = "2026-12-01T09:30:00Z".parse().unwrap();
    let id = ItemId::of_notion_page(&SPRINT_PAGE.try_into().unwrap(), created_at).unwrap();
    alice.add_sprint(id.as_str(), "", NOW);
    bob.add_sprint(id.as_str(), "By Bob", NOW);
    alice.push().await;
    assert_eq!(bob.pull().await.conflicts, 0);
    bob.push().await;
    assert_eq!(alice.pull().await.conflicts, 0);
    assert_eq!(alice.sprints(), [id.as_str()]);
    assert_eq!(alice.get(id.as_str(), "goal"), json!("By Bob"));
    let files = team.contents().into_keys();
    assert_eq!(files.filter(|path| path.starts_with("sprints/")).count(), 1);
}

/// For the tickets of a Notion page.
impl Computer {
    /// Adds a ticket synced with `TICKET_PAGE`, with a link to it, as created at `created_at`.
    fn add_synced(&self, id: &str, link: &str, created_at: i64) {
        self.execute(&format!(
            "INSERT INTO tickets (id, title, position, notion_page_id, created_at, updated_at)
             VALUES ('{id}', 'From Notion', '80', '{TICKET_PAGE}', {created_at}, {created_at});
             INSERT INTO ticket_links (id, ticket_id, kind, url, notion_id, created_at)
             VALUES ('{link}', '{id}', 'notion', 'https://www.notion.so/{TICKET_PAGE}', '{TICKET_PAGE}', {created_at});"
        ));
    }

    fn add_link(&self, ticket: &str, id: &str, url: &str) {
        self.execute(&format!(
            "INSERT INTO ticket_links (id, ticket_id, kind, url, created_at)
             VALUES ('{id}', '{ticket}', 'url', '{url}', {NOW})"
        ));
    }

    /// The IDs of the tickets that aren't deleted.
    fn tickets(&self) -> Vec<String> {
        let tickets = self.items().into_iter().filter_map(|item| match item {
            TeamFile::Ticket(ticket) if ticket.deleted_at.is_none() => Some(ticket.id.to_string()),
            _ => None,
        });
        tickets.collect()
    }

    /// The addresses of the links of a ticket.
    fn urls(&self, id: &str) -> Vec<String> {
        let links = self.get(id, "links");
        let links = links.as_array().unwrap().iter();
        links
            .map(|link| link["url"].as_str().unwrap().into())
            .collect()
    }
}

#[tokio::test]
async fn a_new_ticket_and_an_existing_one_of_the_same_page_are_merged() {
    // Whoever has the oldest one, and by ID when they're as old
    for (existing_at, new_at, kept) in [
        (NOW - 60, NOW, FIRST),
        (NOW, NOW - 60, SECOND),
        (NOW, NOW, FIRST),
    ] {
        let team = team(false);
        let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
        alice.add_synced(FIRST, FIRST, existing_at);
        alice.set(
            FIRST,
            "day = '2026-12-22', description = 'Existing', urgent = 1",
        );
        alice.add_link(FIRST, OTHER, "https://example.org/");
        bob.add_synced(SECOND, SECOND, new_at);
        bob.set(
            SECOND,
            "day = '2026-12-23', description = 'New', assignee = 'bob'",
        );
        bob.execute(&format!(
            "INSERT INTO ticket_tags (ticket_id, tag_id) VALUES ('{SECOND}', '{TAG}')"
        ));
        bob.push().await;
        assert_eq!(alice.pull().await.conflicts, 0);
        alice.push().await;
        assert_eq!(bob.pull().await.conflicts, 0);

        let (day, description) = match kept {
            FIRST => ("2026-12-22", "Existing\n\nNew"),
            _ => ("2026-12-23", "New\n\nExisting"),
        };
        for computer in [&alice, &bob] {
            assert_eq!(computer.tickets(), [kept]);
            assert_eq!(computer.get(kept, "day"), json!(day));
            assert_eq!(computer.get(kept, "description"), json!(description));
            assert_eq!(computer.get(kept, "assignee"), json!("bob"));
            assert_eq!(computer.get(kept, "urgent"), json!(true));
            assert_eq!(computer.get(kept, "tagIds"), json!([TAG]));
            let mut urls = computer.urls(kept);
            urls.sort();
            let page = format!("https://www.notion.so/{TICKET_PAGE}");
            assert_eq!(urls, ["https://example.org/", &page]);
            assert_eq!(computer.status().to_push, 0);
            assert_eq!(computer.pull().await.changed, 0);
        }
    }
}

#[tokio::test]
async fn two_new_tickets_of_the_same_page_are_one_file() {
    let team = team(false);
    let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
    for computer in [&alice, &bob] {
        computer.add_synced(FIRST, FIRST, NOW);
    }
    // Bob read the page after its title changed.
    bob.set(FIRST, "title = 'New title', position = '8180'");
    alice.push().await;
    assert_eq!(bob.pull().await.conflicts, 0);
    bob.push().await;
    assert_eq!(alice.pull().await.conflicts, 0);
    assert_eq!(alice.items(), bob.items());
    assert_eq!(alice.title(FIRST), "New title");
    let files = team.contents().into_keys();
    assert_eq!(files.filter(|path| path.starts_with("tickets/")).count(), 1);
}

#[tokio::test]
async fn a_deleted_ticket_does_not_replace_the_one_of_its_page() {
    let team = team(false);
    let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
    bob.add_synced(SECOND, SECOND, NOW - 60);
    bob.push().await;
    bob.set(SECOND, "deleted_at = 1");
    bob.push().await;
    alice.add_synced(FIRST, FIRST, NOW);
    alice.pull().await;
    assert_eq!(alice.tickets(), [FIRST]);
}

#[tokio::test]
async fn picking_the_page_of_another_chantier_merges_both() {
    let team = team(false);
    let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
    alice.add_chantier((FIRST, "Export", None, NOW));
    alice.change_chantier(FIRST, "notion_page_id = NULL");
    alice.push().await;
    bob.pull().await;
    // Bob links it to the page that Alice imports, and Alice links it to another one.
    bob.change_chantier(FIRST, &format!("notion_page_id = '{PAGE}'"));
    bob.push().await;
    let other = "f".repeat(32);
    alice.change_chantier(FIRST, &format!("notion_page_id = '{other}'"));
    alice.add_chantier((SECOND, "Export", None, NOW));
    assert_eq!(alice.pull().await.conflicts, 1);
    assert_eq!(alice.asked(), [NOTION_PAGE_ID]);
    assert_eq!(alice.chantiers(), [FIRST, SECOND]);

    alice.resolve(FIRST, NOTION_PAGE_ID, Side::Team);
    assert_eq!(alice.chantiers(), [FIRST]);
    assert_eq!(alice.asked(), [""; 0]);
}

/// For the Notion database of the team.
impl Computer {
    fn use_database(&self, title: Option<&str>) {
        let TeamFile::Notion(mut file) = parse("notion.json", FILES[5].1) else {
            panic!("Not a Notion database");
        };
        match title {
            Some(title) => file.database.as_mut().unwrap().title = title.into(),
            None => file.database = None,
        }
        file.updated_by = self.link.member.login.clone();
        let file = TeamFile::Notion(file);
        store::save(&self.state.db().unwrap(), &file, &self.link.member.login).unwrap();
    }

    /// The title of the database, if there's one.
    fn database(&self) -> Option<String> {
        self.items().into_iter().find_map(|item| match item {
            TeamFile::Notion(file) => file.database.map(|database| database.title),
            _ => None,
        })
    }
}

#[tokio::test]
async fn the_notion_database_is_shared_once_picked() {
    let team = team(false);
    let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
    // Given up before anyone knew
    alice.use_database(None);
    alice.push().await;
    assert!(!team.contents().contains_key("notion.json"));

    alice.use_database(Some("Chantiers"));
    assert_eq!(alice.push().await, 1);
    bob.pull().await;
    assert_eq!(bob.database().as_deref(), Some("Chantiers"));

    bob.use_database(None);
    bob.push().await;
    alice.pull().await;
    assert_eq!(alice.database(), None);
    assert!(team.contents()["notion.json"].contains("\"database\": null"));
}

#[tokio::test]
async fn two_notion_databases_are_one_question() {
    let team = team(false);
    let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
    alice.use_database(Some("Ours"));
    bob.use_database(Some("Theirs"));
    bob.push().await;
    alice.pull().await;
    assert_eq!(alice.asked(), ["database"]);
    assert_eq!(alice.database().as_deref(), Some("Ours"));
    resolve(
        &alice.state,
        &alice.link,
        "notion.json",
        "database",
        Side::Team,
    )
    .unwrap();
    assert_eq!(alice.database().as_deref(), Some("Theirs"));
}

#[tokio::test]
async fn discarding_a_rejected_proposal_forgets_its_notion_database() {
    let team = team(true);
    let alice = computer(&team, "alice");
    alice.use_database(Some("Chantiers"));
    alice.propose().await;
    team.reject("alice");
    alice.pull().await;
    discard_closed_proposal(&alice.state, &alice.link).unwrap();
    assert_eq!(alice.database(), None);
    let left = preview(&alice.state, &alice.link).unwrap();
    assert!(left.iter().all(|change| change.path != "notion.json"));
}

/// For the people of Team Recap.
impl Computer {
    /// Picks them: their numbers, which also order them.
    fn pick_people(&self, numbers: &[u32], at: &str) {
        let people: Vec<_> = numbers
            .iter()
            .map(|number| {
                json!({
                    "id": format!("0194a0c0-0000-7000-8000-{number:012}"),
                    "name": format!("Person {number}"),
                    "githubLogin": null,
                })
            })
            .collect();
        let login = &self.link.member.login;
        let changes = json!({ "people": people, "updatedAt": at, "updatedBy": login });
        let file = file_with("recap.json", changes);
        store::save(&self.state.db().unwrap(), &file, login).unwrap();
    }

    fn people(&self) -> Option<Vec<String>> {
        self.items().into_iter().find_map(|item| match item {
            TeamFile::Recap(file) => {
                Some(file.people.into_iter().map(|person| person.name).collect())
            }
            _ => None,
        })
    }
}

#[tokio::test]
async fn the_people_of_the_recap_are_shared_and_merged_without_a_question() {
    let team = team(false);
    let (alice, bob) = (computer(&team, "alice"), computer(&team, "bob"));
    // Nobody, before anyone knew
    alice.pick_people(&[], "2026-12-23T08:00:00Z");
    alice.push().await;
    assert!(!team.contents().contains_key("recap.json"));

    alice.pick_people(&[1, 2], "2026-12-23T08:00:00Z");
    let changes = preview(&alice.state, &alice.link).unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].path, "recap.json");
    assert_eq!(changes[0].summary.name, "People in Team Recap");
    assert_eq!(alice.push().await, 1);
    bob.pull().await;
    assert_eq!(bob.people(), alice.people());

    alice.pick_people(&[2, 1, 3], "2026-12-23T09:00:00Z");
    bob.pick_people(&[1, 4], "2026-12-23T10:00:00Z");
    bob.push().await;
    assert_eq!(alice.pull().await.conflicts, 0);
    // Only Alice changed the order
    let both = ["Person 1", "Person 3", "Person 4"].map(String::from);
    assert_eq!(alice.people().unwrap(), both);
    alice.push().await;
    bob.pull().await;
    assert_eq!(bob.people().unwrap(), both);
    assert_eq!((alice.status().to_push, bob.status().to_push), (0, 0));

    // Everyone removed: the file stays, for the others to know
    bob.pick_people(&[], "2026-12-23T11:00:00Z");
    bob.push().await;
    alice.pull().await;
    assert_eq!(alice.people(), Some(vec![]));
    assert!(team.contents()["recap.json"].contains("\"people\": []"));
}

#[tokio::test]
async fn discarding_a_rejected_proposal_forgets_its_people() {
    let team = team(true);
    let alice = computer(&team, "alice");
    alice.pick_people(&[1], "2026-12-23T08:00:00Z");
    alice.propose().await;
    team.reject("alice");
    alice.pull().await;
    discard_closed_proposal(&alice.state, &alice.link).unwrap();
    assert_eq!(alice.people(), Some(vec![]));
    let left = preview(&alice.state, &alice.link).unwrap();
    assert!(left.iter().all(|change| change.path != "recap.json"));
}
