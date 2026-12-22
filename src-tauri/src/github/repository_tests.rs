use super::{
    super::fake::{own_branch, FakeGitHub, BRANCH, FOLDER, NAME, OWNER},
    *,
};
use crate::team::contract::{self, TestTeam};

const A: &str = "tags/a.json";
const B: &str = "tags/b.json";

fn change(path: &str, content: &str, revision: Option<&String>) -> Change {
    Change {
        path: path.into(),
        content: content.into(),
        revision: revision.cloned(),
    }
}

async fn publication(
    storage: &impl Storage,
    mode: PublishMode,
    changes: Vec<Change>,
) -> Publication {
    Publication {
        version: storage.list().await.unwrap().version,
        proposal_version: match storage.proposal().await.unwrap() {
            Proposal::Open { version, .. } => Some(version),
            _ => None,
        },
        changes,
        summary: Vec::new(),
        mode,
    }
}

async fn publish(
    storage: &impl Storage,
    mode: PublishMode,
    changes: Vec<Change>,
) -> StorageResult<Published> {
    storage
        .publish(&publication(storage, mode, changes).await)
        .await
}

async fn merge(storage: &impl Storage, changes: Vec<Change>) -> BTreeMap<String, String> {
    match publish(storage, PublishMode::Merge, changes).await.unwrap() {
        Published::Merged { revisions } => revisions,
        published => panic!("Not merged: {published:?}"),
    }
}

async fn propose(storage: &impl Storage, changes: Vec<Change>) {
    let published = publish(storage, PublishMode::Propose, changes)
        .await
        .unwrap();
    assert!(
        matches!(published, Published::Proposed { refusal: None, .. }),
        "{published:?}"
    );
}

#[tokio::test]
async fn github_respects_the_contract() {
    contract::check(FakeGitHub::new).await;
}

#[tokio::test]
async fn github_respects_the_contract_with_every_merge_method() {
    for method in ["merge", "rebase"] {
        contract::check(|| {
            let github = FakeGitHub::new();
            github.set(|settings| settings.methods = vec![method]);
            github
        })
        .await;
    }
}

#[tokio::test]
async fn a_push_is_one_commit_through_a_pull_request() {
    let github = FakeGitHub::new();
    let before = github.files(BRANCH);
    let storage = github.member("a");
    let changes = [A, B, "tags/c.json"].map(|path| change(path, "1", None));
    propose(&storage, changes.to_vec()).await;
    let own = own_branch("a");
    assert_eq!(github.files(BRANCH), before);
    assert_eq!(github.messages(&own), ["todai: 3 changed items", "First"]);
    assert_eq!(
        github.changes(),
        [
            "POST /repos/acme/tickets/git/trees",
            "POST /repos/acme/tickets/git/commits",
            "POST /repos/acme/tickets/git/refs",
            "POST /repos/acme/tickets/pulls",
        ]
    );

    // The files next to the team folder stay as they are
    let published = publish(&storage, PublishMode::Merge, changes.to_vec())
        .await
        .unwrap();
    assert!(
        matches!(published, Published::Merged { .. }),
        "{published:?}"
    );
    let mut after = github.files(BRANCH);
    for path in [A, B, "tags/c.json"] {
        assert_eq!(
            after.remove(&format!("{FOLDER}/{path}")).as_deref(),
            Some("1")
        );
    }
    assert_eq!(after, before);
    // Already on the branch: merged without another commit
    assert_eq!(
        github.messages(BRANCH),
        ["todai: 3 changed items\n\nSynchronized by todai.", "First"]
    );
    assert_eq!(github.branches(), [BRANCH], "Its branch is deleted");
    assert_eq!(github.pulls().len(), 1);
}

#[tokio::test]
async fn the_folder_can_be_the_root_of_the_repository() {
    let github = FakeGitHub::new();
    let storage = github.storage("a", BRANCH, "");
    assert!(storage
        .list()
        .await
        .unwrap()
        .revisions
        .contains_key("README.md"));
    merge(&storage, vec![change(A, "1", None)]).await;
    assert_eq!(github.files(BRANCH)[A], "1");
}

#[tokio::test]
async fn a_push_during_a_review_updates_the_same_pull_request() {
    let github = FakeGitHub::new();
    let (storage, teammate) = (github.member("a"), github.member("b"));
    propose(&storage, vec![change(A, "1", None)]).await;
    github.amend("a", A, "reviewed");
    let reviewed = github.head(&own_branch("a"));
    merge(&teammate, vec![change(B, "team", None)]).await;

    propose(&storage, vec![change(A, "2", None)]).await;
    assert_eq!(github.pulls().len(), 2, "One for each member");
    let own = own_branch("a");
    assert!(
        github.has(&own, &reviewed),
        "The commit of the reviewer is still there"
    );
    assert!(
        github.has(&own, &github.head(BRANCH)),
        "With the team version"
    );
    let files = github.files(&own);
    assert_eq!(files[&format!("{FOLDER}/{A}")], "2");
    assert_eq!(files[&format!("{FOLDER}/{B}")], "team");
}

#[tokio::test]
async fn an_interrupted_push_uses_the_same_branch() {
    let github = FakeGitHub::new();
    let storage = github.member("a");
    let unavailable = (502, Vec::new(), String::new());
    github.during("POST /repos/acme/tickets/pulls", move |github| {
        github.set(|settings| settings.down = Some(unavailable));
    });
    let changes = vec![change(A, "1", None)];
    let failed = publish(&storage, PublishMode::Merge, changes.clone()).await;
    assert_eq!(failed, Err(StorageProblem::Offline));
    github.set(|settings| settings.down = None);
    assert_eq!((github.branches().len(), github.pulls().len()), (2, 0));

    propose(&storage, changes).await;
    assert_eq!((github.branches().len(), github.pulls().len()), (2, 1));
}

#[tokio::test]
async fn a_branch_that_stays_after_a_merge_is_used_again() {
    let github = FakeGitHub::new();
    let storage = github.member("a");
    for (content, count) in [("1", 1), ("2", 2)] {
        let revisions = storage.list().await.unwrap().revisions;
        propose(&storage, vec![change(A, content, revisions.get(A))]).await;
        github.accept("a");
        assert_eq!(github.files(BRANCH)[&format!("{FOLDER}/{A}")], content);
        assert_eq!(github.pulls().len(), count);
    }
}

#[tokio::test]
async fn nothing_left_to_review_closes_the_pull_request() {
    let github = FakeGitHub::new();
    let storage = github.member("a");
    propose(&storage, vec![change(A, "1", None)]).await;
    assert_eq!(merge(&storage, Vec::new()).await, BTreeMap::new());
    assert!(matches!(
        storage.proposal().await.unwrap(),
        Proposal::Rejected { .. }
    ));
    assert_eq!(github.branches(), [BRANCH]);
    assert_eq!(github.messages(BRANCH), ["First"]);
}

#[tokio::test]
async fn a_teammate_who_merges_first_is_not_a_rule_of_the_repository() {
    // The same file: the push starts again
    let github = FakeGitHub::new();
    let storage = github.member("a");
    let file = format!("{FOLDER}/{A}");
    let path = file.clone();
    github.during("PUT", move |github| github.commit(&path, Some(b"theirs")));
    let published = publish(&storage, PublishMode::Merge, vec![change(A, "ours", None)]).await;
    assert_eq!(published, Ok(Published::Outdated));
    assert_eq!(github.files(BRANCH)[&file], "theirs");

    // Another file: nothing to merge again
    let github = FakeGitHub::new();
    let storage = github.member("a");
    let other = format!("{FOLDER}/{B}");
    github.during("PUT", move |github| github.commit(&other, Some(b"theirs")));
    let revisions = merge(&storage, vec![change(A, "ours", None)]).await;
    assert_eq!(revisions.keys().collect::<Vec<_>>(), [A]);

    // A rule: the pull request waits, and isn't tried again
    let github = FakeGitHub::new();
    github.require_reviews();
    let storage = github.member("a");
    let published = publish(&storage, PublishMode::Merge, vec![change(A, "1", None)]).await;
    let expected = Published::Proposed {
        url: "https://github.com/acme/tickets/pull/1".into(),
        refusal: Some("At least 1 approving review is required.".into()),
    };
    assert_eq!(published, Ok(expected));
    let merges = github
        .changes()
        .into_iter()
        .filter(|change| change.starts_with("PUT"));
    assert_eq!(merges.count(), 1);
}

#[tokio::test]
async fn a_pull_request_merged_with_an_older_team_version_gets_the_new_one() {
    let github = FakeGitHub::new();
    let storage = github.member("a");
    let changes = vec![change(A, "1", None)];
    propose(&storage, changes.clone()).await;
    github.commit("README.md", Some(b"New"));
    propose(&storage, changes).await;
    assert!(github.has(&own_branch("a"), &github.head(BRANCH)));
}

#[tokio::test]
async fn a_commit_of_a_reviewer_during_a_push_is_not_lost() {
    for request in [
        "POST /repos/acme/tickets/git/trees",
        "PATCH /repos/acme/tickets/git/refs",
        "PUT",
    ] {
        let github = FakeGitHub::new();
        let storage = github.member("a");
        propose(&storage, vec![change(A, "1", None)]).await;
        github.during(request, |github| github.amend("a", B, "reviewed"));
        let published = publish(&storage, PublishMode::Merge, vec![change(A, "2", None)]).await;
        assert_eq!(published, Ok(Published::Outdated), "{request}");
        assert_eq!(
            github.files(&own_branch("a"))[&format!("{FOLDER}/{B}")],
            "reviewed"
        );
        assert_eq!(github.messages(BRANCH), ["First"]);
    }
}

#[tokio::test]
async fn tells_changes_of_reviewers_from_those_of_the_team() {
    let github = FakeGitHub::new();
    let storage = github.member("a");
    github.commit(&format!("{FOLDER}/{B}"), Some(b"team"));
    let amended = || async {
        let Proposal::Open { version, .. } = storage.proposal().await.unwrap() else {
            panic!("No open proposal");
        };
        let amendments = storage.amendments(&version).await.unwrap().into_iter();
        amendments
            .map(|file| {
                (
                    file.path,
                    file.before.unwrap_or_default(),
                    file.content.unwrap(),
                )
            })
            .collect::<Vec<_>>()
    };
    let expected =
        |path: &str, before: &str, content: &str| (path.into(), before.into(), content.into());
    propose(&storage, vec![change(A, "1", None)]).await;
    github.commit(&format!("{FOLDER}/{B}"), Some(b"team again"));
    github.update_branch("a");
    assert_eq!(amended().await, [], "Only the team's");
    github.amend("a", B, "reviewed");
    github.amend("a", A, "2");
    assert_eq!(
        amended().await,
        [expected(A, "1", "2"), expected(B, "team", "reviewed")]
    );

    // Also when its last commit was replaced, from the one before
    propose(&storage, vec![change(A, "3", None)]).await;
    assert_eq!(amended().await, []);
    github.rewrite("a", A, "4");
    let amended = amended().await;
    assert!(amended.contains(&expected(A, "1", "4")), "{amended:?}");
}

#[tokio::test]
async fn waits_until_github_knows_whether_it_can_merge() {
    let github = FakeGitHub::new();
    github.set(|settings| settings.pending_merges = MERGE_ATTEMPTS - 1);
    merge(&github.member("a"), vec![change(A, "1", None)]).await;

    let github = FakeGitHub::new();
    github.set(|settings| settings.pending_merges = usize::MAX);
    let published = publish(
        &github.member("a"),
        PublishMode::Merge,
        vec![change(A, "1", None)],
    )
    .await;
    assert!(
        matches!(
            published,
            Ok(Published::Proposed {
                refusal: Some(_),
                ..
            })
        ),
        "{published:?}"
    );
}

#[tokio::test]
async fn a_merge_that_cannot_be_listed_is_still_one() {
    let github = FakeGitHub::new();
    // After the merge, its branch is deleted, then its files are listed
    github.during("DELETE", |github| {
        github.set(|settings| settings.down = Some((502, Vec::new(), String::new())));
    });
    let storage = github.member("a");
    assert_eq!(
        merge(&storage, vec![change(A, "1", None)]).await,
        BTreeMap::new()
    );
}

#[tokio::test]
async fn many_files_are_read_and_created_in_groups() {
    let github = FakeGitHub::new();
    let storage = github.member("a");
    let count = MAX_CREATED + 1;
    let changes: Vec<Change> = (0..count)
        .map(|i| change(&format!("tickets/{}/{i}.json", i % 3), &i.to_string(), None))
        .collect();
    merge(&storage, changes.clone()).await;
    let trees = github
        .changes()
        .into_iter()
        .filter(|change| change.ends_with("/git/trees"));
    assert_eq!(trees.count(), 2);
    assert_eq!(github.messages(BRANCH).len(), 2, "One commit");

    // Also when there are too many to list them at once
    github.set(|settings| settings.max_listed = 100);
    let teammate = github.member("b");
    let listing = teammate.list().await.unwrap();
    assert_eq!(listing.revisions.len(), count);
    let paths: Vec<String> = listing.revisions.keys().cloned().collect();
    let read = teammate.read(&listing.version, &paths).await.unwrap();
    let read: BTreeMap<_, _> = read
        .into_iter()
        .map(|file| (file.path, file.content.unwrap()))
        .collect();
    let expected = changes
        .into_iter()
        .map(|change| (change.path, change.content))
        .collect();
    assert_eq!(read, expected);
    let requests = github.requests();
    let queries = requests.iter().filter(|request| request.path == "/graphql");
    assert_eq!(queries.count(), 3);
}

#[tokio::test]
async fn reads_long_texts_and_tells_what_is_not_text() {
    let github = FakeGitHub::new();
    let long = "é".repeat(50);
    github.commit(&format!("{FOLDER}/{A}"), Some(long.as_bytes()));
    github.commit(&format!("{FOLDER}/{B}"), Some(&[0xff, 0xfe]));
    github.set(|settings| settings.max_text = 20);
    let storage = github.member("a");
    let listing = storage.list().await.unwrap();
    let files = storage
        .read(&listing.version, &[A.into(), B.into()])
        .await
        .unwrap();
    let contents: Vec<Option<&str>> = files.iter().map(|file| file.content.as_deref()).collect();
    assert_eq!(contents, [Some(long.as_str()), None]);
}

#[tokio::test]
async fn refuses_to_publish_where_it_should_not() {
    type Change = fn(&mut super::super::fake::Settings);
    let cases: [(Change, &str); 4] = [
        (
            |settings| settings.is_private = false,
            "acme/tickets is public",
        ),
        (
            |settings| settings.can_write = false,
            "write access is necessary",
        ),
        (
            |settings| settings.is_archived = true,
            "write access is necessary",
        ),
        (
            |settings| settings.refuses_branches = true,
            "Repository rule violations found",
        ),
    ];
    for (set, message) in cases {
        let github = FakeGitHub::new();
        github.set(set);
        let storage = github.member("a");
        storage.list().await.expect("It can still be pulled");
        let error = publish(&storage, PublishMode::Merge, vec![change(A, "1", None)])
            .await
            .unwrap_err();
        assert!(error.to_string().contains(message), "{error}");
        assert_eq!((github.branches().len(), github.pulls().len()), (1, 0));
    }
}

#[tokio::test]
async fn tells_what_github_refused() {
    let github = FakeGitHub::new();
    let missing = github
        .storage("a", "nope", FOLDER)
        .list()
        .await
        .unwrap_err();
    assert_eq!(
        missing.to_string(),
        "The branch nope of acme/tickets was not found"
    );
    let file = github
        .storage("a", BRANCH, "README.md")
        .list()
        .await
        .unwrap_err();
    assert_eq!(file.to_string(), "README.md is not a folder");

    let sso = "required; url=https://github.com/orgs/acme/sso?authorization_request=SECRET";
    let error = |status, message: &str| {
        (
            status,
            Vec::new(),
            json!({ "message": message }).to_string(),
        )
    };
    let mut with_sso = error(403, "Resource protected by organization SAML enforcement.");
    with_sso.1.push(("x-github-sso", sso.into()));
    let location = format!("{OWNER}/{NAME}");
    let cases = [
        (error(404, "Not Found"), "The repository acme/tickets, or your access to it, was not found"),
        (error(403, "Forbidden"), "Access refused to acme/tickets, to read it"),
        (error(409, "Git Repository is empty."), "acme/tickets is empty: add a first file to it on GitHub"),
        (error(401, "Bad credentials"), "Sign in again to synchronize: run `gh auth login` with the account a"),
        (error(503, ""), "The team's storage is unreachable"),
        (with_sso, "The organization of acme/tickets requires a single sign-on: authorize the GitHub CLI for it on GitHub"),
    ];
    for (down, message) in cases {
        let is_sso = !down.1.is_empty();
        github.set(|settings| settings.down = Some(down));
        let error = github.member("a").list().await.unwrap_err();
        assert_eq!(error.to_string(), message);
        if is_sso {
            let url = Some("https://github.com/orgs/acme/sso?authorization_request=SECRET".into());
            let location = location.clone();
            assert_eq!(error, StorageProblem::SsoRequired { location, url });
        }
        assert!(!error.to_string().contains("SECRET"));
    }
}

#[tokio::test]
async fn the_token_is_only_in_its_header() {
    let github = FakeGitHub::new();
    let storage = github.member("a");
    merge(&storage, vec![change(A, "1", None)]).await;
    let requests = github.requests();
    assert!(!requests.is_empty());
    for request in requests {
        assert_eq!(request.header("authorization"), Some("Bearer t1"));
        let others = request
            .headers
            .iter()
            .filter(|(name, _)| name != "authorization");
        assert!(others.into_iter().all(|(_, value)| !value.contains("t1")));
        assert!(!request.path.contains("t1") && !request.body.contains("t1"));
    }
}

#[test]
fn a_location_never_leaves_the_repository() {
    let location = |folder: &str| Location::new(OWNER, NAME, "main", folder);
    assert_eq!(location("").unwrap().folder, [""; 0]);
    assert_eq!(location("/").unwrap().folder, [""; 0]);
    assert_eq!(
        location("/shared/todai/").unwrap().folder,
        ["shared", "todai"]
    );
    for folder in ["..", "a/../b", "a//b", ".", "a\\b", "a\nb"] {
        assert!(location(folder).is_err(), "{folder:?}");
    }
    assert!(Location::new("a/b", NAME, "main", "").is_err());
    assert!(Location::new(OWNER, "..", "main", "").is_err());
    assert!(Location::new(OWNER, NAME, "", "").is_err());
}

#[test]
fn the_description_lists_the_changes_in_words() {
    let item = |kind, name: &str, change| ItemSummary {
        kind,
        name: name.into(),
        change,
    };
    let summary = [
        item("ticket", "Fix the export", ItemChange::Added),
        item(
            "ticket",
            "Other",
            ItemChange::Edited(vec!["title".into(), "day".into()]),
        ),
        item("sprint", "Sprint 12", ItemChange::Deleted),
        item("tag", " ", ItemChange::Restored),
    ];
    assert_eq!(
        describe(&title(4), &summary),
        "todai: 4 changed items

- New ticket: `Fix the export`
- Edited ticket: `Other` (title, day)
- Deleted sprint: `Sprint 12`
- Restored tag: `(untitled)`
"
    );
    assert_eq!(title(1), "todai: 1 changed item");

    let many = vec![item("ticket", &"#".repeat(500), ItemChange::Added); 5_000];
    let description = describe(&title(5_000), &many);
    assert!(description.ends_with("- And 4900 more\n"));
    assert!(description.chars().count() < 65_536);
}

#[test]
fn a_title_is_never_a_mention_nor_a_reference() {
    for (title, inert_title) in [
        ("ask @octocat", "`ask @\u{2060}octocat`"),
        ("fixes #12", "`fixes #\u{2060}12`"),
        ("Closes: gh-12", "`Closes: gh-\u{2060}12`"),
        ("closes acme/tickets#12", "`closes acme/\u{2060}tickets#\u{2060}12`"),
        (
            "resolves https://github.com/acme/tickets/issues/12",
            "`resolves https:/\u{2060}/\u{2060}github.com/\u{2060}acme/\u{2060}tickets/\u{2060}issues/\u{2060}12`",
        ),
        ("a`b` @x\n\n- fixes #1", "`a'b' @\u{2060}x  - fixes #\u{2060}1`"),
        ("half-done", "`half-done`"),
    ] {
        assert_eq!(inert(title), inert_title);
    }
}

/// The token of the GitHub CLI's active account, whoever it's asked for.
struct ActiveAccount;

impl TokenSource for ActiveAccount {
    async fn token(&self, _login: &str) -> std::result::Result<String, IntegrationProblem> {
        let gh = crate::gh::GhFinder::default()
            .get(false)
            .await
            .expect("gh is installed");
        let output = std::process::Command::new(gh.path())
            .args(["auth", "token", "--hostname", "github.com"])
            .output()
            .unwrap();
        Ok(String::from_utf8(output.stdout).unwrap().trim().into())
    }
}

/// Only reads GitHub's public demo repository: run with `cargo test -- --ignored`.
#[tokio::test]
#[ignore = "depends on the machine's GitHub CLI, signed in, and on github.com"]
async fn real_github_answers_the_requests_that_read() {
    let github = GitHub::new().unwrap();
    let location = Location::new("octocat", "Hello-World", "master", "").unwrap();
    let login: Login = "octocat".try_into().unwrap();
    let storage = GitHubStorage::new(&github, &ActiveAccount, login, location, "todai-test");
    let listing = storage.list().await.unwrap();
    let files = storage
        .read(&listing.version, &["README".into()])
        .await
        .unwrap();
    assert_eq!(files[0].content.as_deref(), Some("Hello World!\n"));
    let blob = listing.revisions["README"].as_str();
    assert_eq!(storage.api.content(blob).await.unwrap(), files[0].content);
    assert_eq!(storage.proposal().await.unwrap(), Proposal::None);
    assert!(
        storage
            .origin_of(&listing.version, &listing.version)
            .await
            .unwrap()
            == listing.revisions
    );
    assert!(!storage.api.commit(&listing.version).await.unwrap().is_own());

    let repository = storage.api.repository().await.unwrap();
    assert!(
        !repository.is_private && !repository.can_write(),
        "{repository:?}"
    );
    let refused = storage.check().await.unwrap_err().to_string();
    assert_eq!(
        refused,
        "octocat/Hello-World is public: anyone could read the team's tickets"
    );
}
