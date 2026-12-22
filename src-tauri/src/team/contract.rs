//! What every storage must do, as tests: see `check`.

use std::collections::BTreeMap;

use super::storage::{
    Amendment, Change, Listing, Proposal, Publication, PublishMode, Published, Storage, StoredFile,
};

/// A new team folder in a storage, with what happens to it from outside of todai.
pub trait TestTeam {
    type Member: Storage;

    /// The storage as the member `login` uses it: several can at once.
    fn member(&self, login: &str) -> Self::Member;
    /// Accepts the open proposal of `login`.
    fn accept(&self, login: &str);
    /// Closes the open proposal of `login` without accepting it.
    fn reject(&self, login: &str);
    /// Changes a file in the open proposal of `login`, as a reviewer.
    fn amend(&self, login: &str, path: &str, content: &str);
    /// Refuses to merge what nobody reviewed, from now on. `false` if the storage can't.
    fn require_reviews(&self) -> bool;
}

const A: &str = "tags/0194a0c0-0000-7000-8000-00000000000a.json";
const B: &str = "tags/0194a0c0-0000-7000-8000-00000000000b.json";
const C: &str = "tags/0194a0c0-0000-7000-8000-00000000000c.json";

/// Checks that the storage of the empty folders made by `new` respects the contract of `Storage`.
pub async fn check<T: TestTeam>(new: impl Fn() -> T) {
    merges_changes_with_new_revisions(&new()).await;
    reads_the_version_that_was_listed(&new()).await;
    refuses_all_the_changes_if_one_is_outdated(&new()).await;
    if new().member("a").has_proposals() {
        proposes_without_changing_the_team_version(&new()).await;
        replaces_the_open_proposal(&new()).await;
        tells_a_proposal_was_rejected(&new()).await;
        tells_what_a_reviewer_changed(&new()).await;
        proposes_what_it_may_not_merge(&new()).await;
    } else {
        merges_even_if_asked_to_propose(&new()).await;
    }
}

fn change(path: &str, content: &str, revision: Option<&String>) -> Change {
    Change {
        path: path.into(),
        content: content.into(),
        revision: revision.cloned(),
    }
}

/// Publishes `changes` as todai does, on top of the current team version and of the open proposal.
async fn publish(storage: &impl Storage, mode: PublishMode, changes: Vec<Change>) -> Published {
    let proposal_version = match storage.proposal().await.unwrap() {
        Proposal::Open { version, .. } => Some(version),
        _ => None,
    };
    let version = storage.list().await.unwrap().version;
    let publication = Publication {
        reviewers: Vec::new(),
        version,
        proposal_version,
        changes,
        summary: Vec::new(),
        mode,
    };
    storage.publish(&publication).await.unwrap()
}

async fn merge(storage: &impl Storage, changes: Vec<Change>) -> BTreeMap<String, String> {
    match publish(storage, PublishMode::Merge, changes).await {
        Published::Merged { revisions } => revisions,
        published => panic!("Not merged: {published:?}"),
    }
}

async fn read(storage: &impl Storage, listing: &Listing) -> BTreeMap<String, String> {
    let paths: Vec<String> = listing.revisions.keys().cloned().collect();
    let files = storage.read(&listing.version, &paths).await.unwrap();
    assert_eq!(files.len(), paths.len());
    files
        .into_iter()
        .map(
            |StoredFile {
                 path,
                 revision,
                 content,
             }| {
                assert_eq!(listing.revisions[&path], revision);
                (path, content.unwrap())
            },
        )
        .collect()
}

fn contents(files: &[(&str, &str)]) -> BTreeMap<String, String> {
    files
        .iter()
        .map(|(path, content)| (path.to_string(), content.to_string()))
        .collect()
}

async fn merges_changes_with_new_revisions(team: &impl TestTeam) {
    let (first, second) = (team.member("a"), team.member("b"));
    let listing = first.list().await.unwrap();
    assert!(listing.revisions.is_empty(), "A new folder is empty");

    let published = merge(&first, vec![change(A, "1", None), change(B, "é", None)]).await;
    let listing = second.list().await.unwrap();
    assert_eq!(listing.revisions, published);
    assert_eq!(
        read(&second, &listing).await,
        contents(&[(A, "1"), (B, "é")])
    );

    // Only the revision of the changed file changes
    let published = merge(&second, vec![change(A, "2", Some(&listing.revisions[A]))]).await;
    let updated = first.list().await.unwrap();
    assert_ne!(updated.revisions[A], listing.revisions[A]);
    assert_eq!(updated.revisions[A], published[A]);
    assert_eq!(updated.revisions[B], listing.revisions[B]);
    assert_eq!(
        read(&first, &updated).await,
        contents(&[(A, "2"), (B, "é")])
    );
}

async fn reads_the_version_that_was_listed(team: &impl TestTeam) {
    let storage = team.member("a");
    let published = merge(&storage, vec![change(A, "1", None)]).await;
    let listing = storage.list().await.unwrap();
    merge(&storage, vec![change(A, "2", published.get(A))]).await;

    let paths = [A.to_string(), B.to_string()];
    let files = storage.read(&listing.version, &paths).await.unwrap();
    assert_eq!(files.len(), 1, "A missing file is left out");
    // Its past content, or the current one with its revision
    let is_past = files[0].revision == listing.revisions[A];
    assert_eq!(
        files[0].content.as_deref(),
        Some(if is_past { "1" } else { "2" })
    );
}

async fn refuses_all_the_changes_if_one_is_outdated(team: &impl TestTeam) {
    let (first, second) = (team.member("a"), team.member("b"));
    let known = merge(&first, vec![change(A, "1", None)]).await;
    merge(&first, vec![change(A, "2", known.get(A))]).await;

    let before = second.list().await.unwrap();
    for outdated in [
        // Changed since
        change(A, "3", known.get(A)),
        // There already
        change(A, "3", None),
    ] {
        let changes = vec![change(B, "3", None), outdated];
        let published = publish(&second, PublishMode::Merge, changes).await;
        assert_eq!(published, Published::Outdated);
    }
    assert_eq!(second.list().await.unwrap().revisions, before.revisions);
    // The one that's not there anymore
    let changes = vec![change(B, "3", known.get(A))];
    assert_eq!(
        publish(&second, PublishMode::Merge, changes).await,
        Published::Outdated
    );
}

async fn merges_even_if_asked_to_propose(team: &impl TestTeam) {
    let storage = team.member("a");
    let published = publish(&storage, PublishMode::Propose, vec![change(A, "1", None)]).await;
    assert!(
        matches!(published, Published::Merged { .. }),
        "{published:?}"
    );
    assert_eq!(storage.proposal().await.unwrap(), Proposal::None);
}

async fn propose(storage: &impl Storage, changes: Vec<Change>) -> String {
    match publish(storage, PublishMode::Propose, changes).await {
        Published::Proposed { url, refusal: None } => url,
        published => panic!("Not proposed: {published:?}"),
    }
}

async fn proposes_without_changing_the_team_version(team: &impl TestTeam) {
    let (first, second) = (team.member("a"), team.member("b"));
    assert_eq!(first.proposal().await.unwrap(), Proposal::None);
    let url = propose(&first, vec![change(A, "1", None)]).await;
    let Proposal::Open { url: open_url, .. } = first.proposal().await.unwrap() else {
        panic!("No open proposal");
    };
    assert_eq!(open_url, url);
    assert!(first.list().await.unwrap().revisions.is_empty());
    // Each member has their own
    assert_eq!(second.proposal().await.unwrap(), Proposal::None);

    team.accept("a");
    assert_eq!(first.proposal().await.unwrap(), Proposal::Accepted);
    let listing = second.list().await.unwrap();
    assert_eq!(read(&second, &listing).await, contents(&[(A, "1")]));
}

async fn replaces_the_open_proposal(team: &impl TestTeam) {
    let storage = team.member("a");
    propose(&storage, vec![change(A, "1", None), change(B, "1", None)]).await;
    let Proposal::Open { version, .. } = storage.proposal().await.unwrap() else {
        panic!("No open proposal");
    };
    let changes = vec![change(A, "2", None)];
    // Without knowing about the open one, or knowing about a previous state of it
    let list_version = storage.list().await.unwrap().version;
    let mut publication = Publication {
        reviewers: Vec::new(),
        version: list_version,
        proposal_version: None,
        changes: changes.clone(),
        summary: Vec::new(),
        mode: PublishMode::Propose,
    };
    assert_eq!(
        storage.publish(&publication).await.unwrap(),
        Published::Outdated
    );
    team.amend("a", A, "3");
    publication.proposal_version = Some(version);
    assert_eq!(
        storage.publish(&publication).await.unwrap(),
        Published::Outdated
    );

    // What isn't in the changes anymore isn't proposed anymore
    merge(&storage, changes).await;
    let listing = storage.list().await.unwrap();
    assert_eq!(read(&storage, &listing).await, contents(&[(A, "2")]));
}

async fn tells_a_proposal_was_rejected(team: &impl TestTeam) {
    let storage = team.member("a");
    let url = propose(&storage, vec![change(A, "1", None)]).await;
    team.reject("a");
    assert_eq!(
        storage.proposal().await.unwrap(),
        Proposal::Rejected { url }
    );
    assert!(storage.list().await.unwrap().revisions.is_empty());
    // Then a new one can be made
    propose(&storage, vec![change(A, "1", None)]).await;
    assert!(matches!(
        storage.proposal().await.unwrap(),
        Proposal::Open { .. }
    ));
}

async fn tells_what_a_reviewer_changed(team: &impl TestTeam) {
    let (storage, teammate) = (team.member("a"), team.member("b"));
    propose(&storage, vec![change(A, "1", None)]).await;
    // Not a change of the proposal
    merge(&teammate, vec![change(B, "team", None)]).await;
    let amendments = || async {
        let Proposal::Open { version, .. } = storage.proposal().await.unwrap() else {
            panic!("No open proposal");
        };
        storage.amendments(&version).await.unwrap()
    };
    assert_eq!(amendments().await, []);
    let amendment = |path: &str, before: Option<&str>, content: &str| Amendment {
        path: path.into(),
        before: before.map(String::from),
        content: Some(content.into()),
    };
    team.amend("a", A, "reviewed");
    assert_eq!(amendments().await, [amendment(A, Some("1"), "reviewed")]);

    // Once taken into account, it's not one anymore: only what comes next is
    propose(&storage, vec![change(A, "2", None)]).await;
    assert_eq!(amendments().await, []);
    team.amend("a", A, "1");
    team.amend("a", C, "added");
    assert_eq!(
        amendments().await,
        [amendment(A, Some("2"), "1"), amendment(C, None, "added")]
    );
}

async fn proposes_what_it_may_not_merge(team: &impl TestTeam) {
    if !team.require_reviews() {
        return;
    }
    let storage = team.member("a");
    let published = publish(&storage, PublishMode::Merge, vec![change(A, "1", None)]).await;
    assert!(
        matches!(
            published,
            Published::Proposed {
                refusal: Some(_),
                ..
            }
        ),
        "{published:?}"
    );
    assert!(storage.list().await.unwrap().revisions.is_empty());
}
