//! A storage in memory, for tests: shared by several members, with or without proposals.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, MutexGuard},
};

use super::{
    contract::TestTeam,
    storage::{
        Amendment, Listing, Proposal, Publication, PublishMode, Published, Storage, StorageProblem,
        StorageResult, StoredFile,
    },
};

type Files = BTreeMap<String, (String, Option<String>)>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum State {
    Open,
    Accepted,
    Rejected,
}

#[derive(Debug, Clone)]
struct MemoryProposal {
    state: State,
    /// Changes with each push, and each amendment.
    version: usize,
    /// By path: the expected revision, and the content.
    changes: BTreeMap<String, (Option<String>, String)>,
    /// By path, the content that the member last published.
    published: BTreeMap<String, String>,
}

#[derive(Default)]
struct Folder {
    /// Every version of the files, with their revision: the last one is the team version.
    versions: Vec<Files>,
    proposals: BTreeMap<String, MemoryProposal>,
    counter: usize,
    needs_review: bool,
    offline: bool,
}

impl Folder {
    fn next(&mut self) -> usize {
        self.counter += 1;
        self.counter
    }

    fn files(&self) -> Files {
        self.versions.last().cloned().unwrap_or_default()
    }

    fn write(&mut self, changes: impl IntoIterator<Item = (String, Option<String>)>) -> Files {
        let mut files = self.files();
        for (path, content) in changes {
            let revision = format!("r{}", self.next());
            files.insert(path, (revision, content));
        }
        self.versions.push(files.clone());
        files
    }

    fn accepts(&self, changes: &BTreeMap<String, (Option<String>, String)>) -> bool {
        let files = self.files();
        changes.iter().all(|(path, (expected, _))| {
            files.get(path).map(|(revision, _)| revision) == expected.as_ref()
        })
    }

    fn accept(&mut self, member: &str) -> BTreeMap<String, String> {
        let proposal = self.proposals.get_mut(member).expect("a proposal");
        proposal.state = State::Accepted;
        let changes = proposal.changes.clone();
        let paths: Vec<String> = changes.keys().cloned().collect();
        let files = self.write(
            changes
                .into_iter()
                .map(|(path, (_, content))| (path, Some(content))),
        );
        paths
            .into_iter()
            .map(|path| (files[&path].0.clone(), path))
            .map(|(revision, path)| (path, revision))
            .collect()
    }
}

fn contents(changes: &BTreeMap<String, (Option<String>, String)>) -> BTreeMap<String, String> {
    let changes = changes.iter();
    changes
        .map(|(path, (_, content))| (path.clone(), content.clone()))
        .collect()
}

/// What a member did to the team folder.
type Hook = Box<dyn FnOnce(&MemoryTeam) + Send>;

/// The folder itself, as all its members see it.
#[derive(Clone)]
pub struct MemoryTeam {
    folder: Arc<Mutex<Folder>>,
    has_proposals: bool,
}

impl MemoryTeam {
    pub fn new(has_proposals: bool) -> Self {
        Self {
            folder: Arc::default(),
            has_proposals,
        }
    }

    fn folder(&self) -> MutexGuard<'_, Folder> {
        self.folder.lock().unwrap()
    }

    /// Writes a file directly in the team version, as anyone could by hand.
    pub fn write(&self, path: &str, content: &str) {
        self.folder().write([(path.into(), Some(content.into()))]);
    }

    /// Writes a file that isn't text.
    pub fn write_binary(&self, path: &str) {
        self.folder().write([(path.into(), None)]);
    }

    pub fn delete(&self, path: &str) {
        let mut folder = self.folder();
        let mut files = folder.files();
        files.remove(path).expect("a file");
        folder.versions.push(files);
    }

    /// The content of the text files of the team version.
    pub fn contents(&self) -> BTreeMap<String, String> {
        let files = self.folder().files().into_iter();
        files
            .filter_map(|(path, (_, content))| Some((path, content?)))
            .collect()
    }

    /// The content of the files that `member` proposes.
    pub fn proposed(&self, member: &str) -> BTreeMap<String, String> {
        let folder = self.folder();
        contents(&folder.proposals[member].changes)
    }

    pub fn set_offline(&self, offline: bool) {
        self.folder().offline = offline;
    }
}

impl TestTeam for MemoryTeam {
    type Member = MemoryStorage;

    fn member(&self, login: &str) -> MemoryStorage {
        MemoryStorage {
            team: self.clone(),
            login: login.into(),
            requests: Arc::default(),
            hooks: Arc::default(),
        }
    }

    fn accept(&self, login: &str) {
        let mut folder = self.folder();
        assert!(
            folder.accepts(&folder.proposals[login].changes),
            "Its proposal is outdated"
        );
        folder.accept(login);
    }

    fn reject(&self, login: &str) {
        self.folder().proposals.get_mut(login).unwrap().state = State::Rejected;
    }

    fn amend(&self, login: &str, path: &str, content: &str) {
        let mut folder = self.folder();
        let version = folder.next();
        let expected = folder
            .files()
            .get(path)
            .map(|(revision, _)| revision.clone());
        let proposal = folder.proposals.get_mut(login).unwrap();
        proposal.version = version;
        let change = proposal
            .changes
            .entry(path.into())
            .or_insert((expected, String::new()));
        change.1 = content.into();
    }

    fn require_reviews(&self) -> bool {
        self.folder().needs_review = true;
        true
    }
}

/// The folder, as one of its members synchronizes with it.
pub struct MemoryStorage {
    team: MemoryTeam,
    login: String,
    /// What was asked, as sent.
    requests: Arc<Mutex<Vec<String>>>,
    /// Run at the start of the next requests of this kind.
    hooks: Arc<Mutex<Vec<(&'static str, Hook)>>>,
}

impl MemoryStorage {
    /// What was asked since it was last called, starting with the name of each request.
    pub fn take_requests(&self) -> Vec<String> {
        std::mem::take(&mut self.requests.lock().unwrap())
    }

    /// Runs `hook` during the next request named `request`, before the storage answers it.
    pub fn during(&self, request: &'static str, hook: impl FnOnce(&MemoryTeam) + Send + 'static) {
        self.hooks.lock().unwrap().push((request, Box::new(hook)));
    }

    fn request(&self, name: &'static str, body: &str) -> StorageResult<MutexGuard<'_, Folder>> {
        self.requests.lock().unwrap().push(format!("{name} {body}"));
        let hook = {
            let mut hooks = self.hooks.lock().unwrap();
            let index = hooks.iter().position(|(request, _)| *request == name);
            index.map(|index| hooks.remove(index).1)
        };
        if let Some(hook) = hook {
            hook(&self.team);
        }
        let folder = self.team.folder();
        if folder.offline {
            return Err(StorageProblem::Offline);
        }
        Ok(folder)
    }

    fn url(&self) -> String {
        format!("memory://{}", self.login)
    }
}

impl Storage for MemoryStorage {
    fn has_proposals(&self) -> bool {
        self.team.has_proposals
    }

    async fn list(&self) -> StorageResult<Listing> {
        let folder = self.request("list", "")?;
        let files = folder.files().into_iter();
        Ok(Listing {
            version: folder.versions.len().to_string(),
            revisions: files
                .map(|(path, (revision, _))| (path, revision))
                .collect(),
        })
    }

    async fn read(&self, version: &str, paths: &[String]) -> StorageResult<Vec<StoredFile>> {
        let folder = self.request("read", &format!("{version} {paths:?}"))?;
        let version: usize = version.parse().unwrap();
        let files = &folder.versions[version - 1];
        Ok(paths
            .iter()
            .filter_map(|path| {
                let (revision, content) = files.get(path)?.clone();
                let path = path.clone();
                Some(StoredFile {
                    path,
                    revision,
                    content,
                })
            })
            .collect())
    }

    async fn proposal(&self) -> StorageResult<Proposal> {
        let folder = self.request("proposal", "")?;
        let url = self.url();
        Ok(match folder.proposals.get(&self.login) {
            None => Proposal::None,
            Some(proposal) => match proposal.state {
                State::Open => {
                    let version = proposal.version.to_string();
                    Proposal::Open { version, url }
                }
                State::Accepted => Proposal::Accepted,
                State::Rejected => Proposal::Rejected { url },
            },
        })
    }

    async fn amendments(&self, version: &str) -> StorageResult<Vec<Amendment>> {
        let folder = self.request("amendments", version)?;
        let proposal = &folder.proposals[&self.login];
        let files = folder.files();
        let changes = proposal.changes.iter();
        Ok(changes
            .filter(|(path, (_, content))| proposal.published.get(*path) != Some(content))
            .map(|(path, (_, content))| {
                let team = || files.get(path)?.1.clone();
                Amendment {
                    path: path.clone(),
                    before: proposal.published.get(path).cloned().or_else(team),
                    content: Some(content.clone()),
                }
            })
            .collect())
    }

    async fn publish(&self, publication: &Publication) -> StorageResult<Published> {
        let mut folder = self.request("publish", &format!("{publication:#?}"))?;
        let changes: BTreeMap<_, _> = publication
            .changes
            .iter()
            .cloned()
            .map(|change| (change.path, (change.revision, change.content)))
            .collect();
        let open = folder.proposals.get(&self.login);
        let open = open.filter(|proposal| proposal.state == State::Open);
        let open_version = open.map(|proposal| proposal.version.to_string());
        if !folder.accepts(&changes) || open_version != publication.proposal_version {
            return Ok(Published::Outdated);
        }
        let version = folder.next();
        let proposal = MemoryProposal {
            state: State::Open,
            version,
            published: contents(&changes),
            changes,
        };
        folder.proposals.insert(self.login.clone(), proposal);
        if self.team.has_proposals {
            let refusal = match publication.mode {
                PublishMode::Merge if !folder.needs_review => None,
                PublishMode::Merge => Some("A review is required".to_string()),
                PublishMode::Propose => None,
            };
            if refusal.is_some() || publication.mode == PublishMode::Propose {
                return Ok(Published::Proposed {
                    url: self.url(),
                    refusal,
                });
            }
        }
        let revisions = folder.accept(&self.login);
        if !self.team.has_proposals {
            folder.proposals.clear();
        }
        Ok(Published::Merged { revisions })
    }
}

#[cfg(test)]
mod tests {
    use super::{super::contract, *};

    #[tokio::test]
    async fn the_memory_storage_respects_the_contract() {
        contract::check(|| MemoryTeam::new(false)).await;
        contract::check(|| MemoryTeam::new(true)).await;
    }
}
