//! A team folder in a private GitHub repository: see `team::storage`.
//!
//! The team version is the last commit of the team branch, which todai never commits to: each push goes to a branch of
//! its own, then through a pull request. That branch only moves forward, so nobody's commit is ever lost.

use std::{
    collections::{BTreeMap, HashMap},
    fmt::Write,
    sync::{Mutex, PoisonError},
    time::Duration,
};

use reqwest::Method;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Map, Value};

use super::{
    client::{RestAnswer, RestCall},
    GitHub, TokenSource,
};
use crate::{
    errors::{Result, TodaiError},
    integrations::IntegrationProblem,
    team::{
        files::{Login, TeamFile, TeamPath},
        storage::{
            Amendment, Change, Listing, Proposal, Publication, PublishMode, Published, Storage,
            StorageProblem, StorageResult, StoredFile,
        },
        summary::{ItemChange, ItemSummary},
    },
};

/// The file that makes a folder the one of a team.
const TEAM_FILE: &str = "team.json";

/// Files read per request.
const MAX_READ: usize = 100;

/// Files created per request: GitHub limits how many requests create something, and how long each one takes.
const MAX_CREATED: usize = 200;

/// How many times a merge is asked for, and how long to wait in between: GitHub first computes whether it can merge.
const MERGE_ATTEMPTS: usize = 4;
#[cfg(not(test))]
const MERGE_WAIT: Duration = Duration::from_millis(1_500);
#[cfg(test)]
const MERGE_WAIT: Duration = Duration::from_millis(5);

/// Items listed in the description of a pull request, which GitHub limits to 65,536 characters.
const MAX_DESCRIBED: usize = 100;
const MAX_NAME: usize = 100;

/// Where a team folder is, on github.com.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(try_from = "PlainLocation", into = "PlainLocation")]
pub struct Location {
    owner: String,
    name: String,
    /// The team branch.
    branch: String,
    /// The names of the folders leading to it: none if it's the root of the repository.
    folder: Vec<String>,
}

impl Location {
    /// `folder` is the path of the team folder, empty for the root of the repository.
    pub fn new(owner: &str, name: &str, branch: &str, folder: &str) -> Result<Self> {
        let is_name = |name: &str| {
            !matches!(name, "" | "." | "..")
                && !name.contains(|c: char| c.is_control() || matches!(c, '/' | '\\'))
        };
        let folder: Vec<String> = folder
            .trim_matches('/')
            .split_terminator('/')
            .map(String::from)
            .collect();
        let is_valid = [owner, name].into_iter().all(is_name)
            && branch.split('/').all(is_name)
            && folder.iter().all(|name| is_name(name));
        if !is_valid {
            return Err(TodaiError::CommandError(
                "This is not a folder in a GitHub repository".into(),
            ));
        }
        Ok(Self {
            owner: owner.into(),
            name: name.into(),
            branch: branch.into(),
            folder,
        })
    }
}

/// A `Location` as it's serialized.
#[derive(Serialize, Deserialize)]
struct PlainLocation {
    owner: String,
    name: String,
    branch: String,
    /// The path of the team folder, empty for the root of the repository.
    folder: String,
}

impl TryFrom<PlainLocation> for Location {
    type Error = TodaiError;

    fn try_from(plain: PlainLocation) -> Result<Self> {
        Self::new(&plain.owner, &plain.name, &plain.branch, &plain.folder)
    }
}

impl From<Location> for PlainLocation {
    fn from(location: Location) -> Self {
        Self {
            folder: location.folder.join("/"),
            owner: location.owner,
            name: location.name,
            branch: location.branch,
        }
    }
}

/// A repository, as an account sees it.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    /// `owner/name`: not the one asked for if it was renamed since.
    pub full_name: String,
    /// Whether only some people can read it: possibly all the members of a company, see `visibility`.
    #[serde(rename = "private")]
    pub is_private: bool,
    /// `public`, `private`, or `internal`: all the members of the company can read it.
    pub visibility: Option<String>,
    #[serde(rename = "archived")]
    pub is_archived: bool,
    pub default_branch: String,
    permissions: Option<Permissions>,
    // Only told to those who can write
    allow_squash_merge: Option<bool>,
    allow_merge_commit: Option<bool>,
    allow_rebase_merge: Option<bool>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
struct Permissions {
    push: bool,
}

impl Repository {
    pub fn can_write(&self) -> bool {
        !self.is_archived
            && self
                .permissions
                .as_ref()
                .is_some_and(|granted| granted.push)
    }

    /// Whether all the members of the company that owns it can read it.
    pub fn is_internal(&self) -> bool {
        self.visibility.as_deref() == Some("internal")
    }

    /// Fails if it's public: a team's files are private.
    pub fn ensure_private(&self) -> StorageResult<()> {
        if self.is_private {
            return Ok(());
        }
        Err(StorageProblem::Other {
            message: format!(
                "{} is public: anyone could read the team's tickets",
                self.full_name
            ),
        })
    }

    /// How to merge into it: with a single commit, if allowed.
    fn merge_method(&self) -> &'static str {
        let methods = [
            (self.allow_squash_merge, "squash"),
            (self.allow_merge_commit, "merge"),
            (self.allow_rebase_merge, "rebase"),
        ];
        methods
            .into_iter()
            .find(|(allowed, _)| *allowed == Some(true))
            .map_or("squash", |(_, method)| method)
    }
}

/// A team folder of a repository.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FoundTeam {
    /// Its path, empty for the root of the repository.
    pub folder: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundTeams {
    pub teams: Vec<FoundTeam>,
    /// Whether all the files of the repository could be looked at.
    pub is_complete: bool,
}

/// The API of one repository, as `account`.
pub struct RepositoryApi<'a, T> {
    github: &'a GitHub,
    tokens: &'a T,
    /// As the GitHub CLI spells it, which only finds its token this way.
    account: String,
    owner: String,
    name: String,
}

/// What an operation needs, to tell what GitHub refused.
const READ: &str = "read it";
const WRITE: &str = "change it: write access is necessary";

impl<'a, T: TokenSource> RepositoryApi<'a, T> {
    pub fn new(github: &'a GitHub, tokens: &'a T, account: &str, owner: &str, name: &str) -> Self {
        Self {
            github,
            tokens,
            account: account.into(),
            owner: owner.into(),
            name: name.into(),
        }
    }

    /// The repository, if the account can read it.
    pub async fn repository(&self) -> StorageResult<Repository> {
        self.get(&[], &[]).await
    }

    /// The commit at the head of `branch`, if it exists.
    async fn head(&self, branch: &str) -> StorageResult<Option<String>> {
        let answer = self
            .send(Method::GET, &branch_path("ref", branch), &[], None)
            .await?;
        if answer.status == 404 {
            return Ok(None);
        }
        let reference: Reference = self.expect(&answer, READ)?;
        Ok(Some(reference.object.sha))
    }

    async fn get<R: DeserializeOwned>(
        &self,
        path: &[&str],
        query: &[(&str, &str)],
    ) -> StorageResult<R> {
        let answer = self.send(Method::GET, path, query, None).await?;
        self.expect(&answer, READ)
    }

    async fn change<R: DeserializeOwned>(
        &self,
        method: Method,
        path: &[&str],
        body: Value,
    ) -> StorageResult<R> {
        let answer = self.send(method, path, &[], Some(body)).await?;
        self.expect(&answer, WRITE)
    }

    async fn send(
        &self,
        method: Method,
        path: &[&str],
        query: &[(&str, &str)],
        body: Option<Value>,
    ) -> StorageResult<RestAnswer> {
        let mut call = self.call(method, path);
        for (name, value) in query {
            call = call.query(name, value);
        }
        if let Some(body) = body {
            call = call.body(body);
        }
        self.answer(&call).await
    }

    fn call<'b>(&'b self, method: Method, path: &[&'b str]) -> RestCall<'b> {
        let repository = ["repos", &self.owner, &self.name];
        RestCall::new(method, repository.into_iter().chain(path.iter().copied()))
    }

    async fn answer(&self, call: &RestCall<'_>) -> StorageResult<RestAnswer> {
        let answer = self.github.rest(self.tokens, &self.account, call);
        answer.await.map_err(StorageProblem::from)
    }

    fn expect<R: DeserializeOwned>(
        &self,
        answer: &RestAnswer,
        operation: &str,
    ) -> StorageResult<R> {
        if answer.is_success() {
            answer.json().map_err(StorageProblem::from)
        } else {
            Err(self.refused(answer, operation))
        }
    }

    /// Why GitHub refused `operation`.
    fn refused(&self, answer: &RestAnswer, operation: &str) -> StorageProblem {
        let location = format!("{}/{}", self.owner, self.name);
        if let Some(url) = &answer.sso {
            return StorageProblem::SsoRequired {
                location,
                url: url.clone(),
            };
        }
        let message = answer.message();
        match answer.status {
            403 => StorageProblem::AccessRefused {
                location,
                operation: operation.into(),
            },
            // Also what GitHub answers about a private repository without access to it
            404 => StorageProblem::NotFound {
                location: format!("The repository {location}, or your access to it,"),
            },
            409 if message.contains("empty") => StorageProblem::Other {
                message: format!("{location} is empty: add a first file to it on GitHub"),
            },
            status => StorageProblem::Other {
                message: format!("GitHub answered with HTTP {status}: {message}"),
            },
        }
    }

    /// The content of the files `blobs`, by ID: `None` for one that isn't text.
    async fn contents(&self, blobs: &[&str]) -> StorageResult<HashMap<String, Option<String>>> {
        let mut contents = HashMap::new();
        for chunk in blobs.chunks(MAX_READ) {
            let request = contents_request(&self.owner, &self.name, chunk);
            let envelope = self
                .github
                .graphql(self.tokens, &self.account, &request)
                .await
                .map_err(StorageProblem::from)?;
            let data = envelope.data.unwrap_or_default();
            for (i, id) in chunk.iter().enumerate() {
                let object = data
                    .get("repository")
                    .and_then(|repository| repository.get(alias(i)));
                let blob = object.and_then(|blob| Blob::deserialize(blob).ok());
                let content = match blob {
                    Some(blob) if blob.is_binary == Some(true) => None,
                    Some(Blob {
                        text: Some(text),
                        is_truncated: false,
                        ..
                    }) => Some(text),
                    // Too long for this API, or refused by it: the other one tells why
                    _ => self.content(id).await?,
                };
                contents.insert((*id).to_string(), content);
            }
        }
        Ok(contents)
    }

    async fn content(&self, blob: &str) -> StorageResult<Option<String>> {
        let call = self.call(Method::GET, &["git", "blobs", blob]).raw();
        let answer = self.answer(&call).await?;
        if !answer.is_success() {
            return Err(self.refused(&answer, READ));
        }
        Ok(String::from_utf8(answer.body).ok())
    }

    async fn commit(&self, id: &str) -> StorageResult<Commit> {
        self.get(&["git", "commits", id], &[]).await
    }

    async fn tree(&self, id: &str, is_recursive: bool) -> StorageResult<Tree> {
        let query: &[(&str, &str)] = if is_recursive {
            &[("recursive", "1")]
        } else {
            &[]
        };
        self.get(&["git", "trees", id], query).await
    }

    /// The commit at the head of `branch`, which must exist.
    async fn known_head(&self, branch: &str) -> StorageResult<String> {
        if let Some(head) = self.head(branch).await? {
            return Ok(head);
        }
        // Or it's the repository that can't be read
        let repository = self.repository().await?;
        Err(StorageProblem::NotFound {
            location: format!("The branch {branch} of {}", repository.full_name),
        })
    }

    /// The team folders on `branch`: those with a correct `team.json`.
    pub async fn find_teams(&self, branch: &str) -> StorageResult<FoundTeams> {
        let head = self.known_head(branch).await?;
        // Not one folder at a time if there are too many files: the user can still tell which one it is
        let tree = self.tree(&head, true).await?;
        let mut files: Vec<(&str, &str)> = tree
            .entries
            .iter()
            .filter(|entry| entry.is_file())
            .filter_map(|entry| {
                let folder = entry.path.strip_suffix(TEAM_FILE)?;
                let is_name = folder.is_empty() || folder.ends_with('/');
                is_name.then_some((folder.trim_end_matches('/'), entry.id.as_str()))
            })
            .collect();
        let is_complete = !tree.is_truncated && files.len() <= MAX_READ;
        files.truncate(MAX_READ);
        let ids: Vec<&str> = files.iter().map(|(_, id)| *id).collect();
        let contents = self.contents(&ids).await?;
        let teams = files.into_iter().filter_map(|(folder, id)| {
            let content = contents.get(id)?.as_deref()?;
            match TeamFile::parse(&TeamPath::Team, content) {
                Ok(TeamFile::Team(team)) => Some(FoundTeam {
                    folder: folder.into(),
                    name: team.name,
                }),
                _ => None,
            }
        });
        Ok(FoundTeams {
            teams: teams.collect(),
            is_complete,
        })
    }

    /// The files under the tree `id`, by path, with their ID.
    async fn files(&self, id: &str) -> StorageResult<Files> {
        let mut files = Files::new();
        let mut trees = vec![(String::new(), id.to_string())];
        while let Some((parent, id)) = trees.pop() {
            let mut tree = self.tree(&id, true).await?;
            if tree.is_truncated {
                // Too many files for one answer: one folder at a time
                tree = self.tree(&id, false).await?;
                if tree.is_truncated {
                    return Err(StorageProblem::Other {
                        message: format!("The folder {parent:?} has too many files"),
                    });
                }
                for entry in tree.entries.iter().filter(|entry| entry.kind == "tree") {
                    trees.push((format!("{parent}{}/", entry.path), entry.id.clone()));
                }
            }
            for entry in tree.entries {
                if entry.is_file() {
                    files.insert(format!("{parent}{}", entry.path), entry.id);
                }
            }
        }
        Ok(files)
    }
}

/// The ID of each file, by path.
type Files = BTreeMap<String, String>;

/// The path of `branch` in the API: `ref` to read it, `refs` to change it.
fn branch_path<'b>(kind: &'b str, branch: &'b str) -> Vec<&'b str> {
    ["git", kind, "heads"]
        .into_iter()
        .chain(branch.split('/'))
        .collect()
}

impl From<IntegrationProblem> for StorageProblem {
    fn from(problem: IntegrationProblem) -> Self {
        match problem {
            IntegrationProblem::Offline => StorageProblem::Offline,
            IntegrationProblem::GhMissing => StorageProblem::SignInNeeded {
                how: "install the GitHub CLI (gh), then run `gh auth login`".into(),
            },
            IntegrationProblem::SignedOut { login } => StorageProblem::SignInNeeded {
                how: format!("run `gh auth login` with the account {login}"),
            },
            IntegrationProblem::RateLimited { reset_at } => StorageProblem::Other {
                message: format!("GitHub asks to wait until {reset_at}"),
            },
            problem => StorageProblem::Other {
                message: problem.to_string(),
            },
        }
    }
}

#[derive(Deserialize)]
struct Reference {
    object: Object,
}

#[derive(Deserialize)]
struct Object {
    sha: String,
}

#[derive(Deserialize)]
struct Commit {
    message: String,
    tree: Object,
    parents: Vec<Object>,
}

impl Commit {
    /// Whether it's as todai made it: someone who changes one of its commits, rather than adding another, changes its
    /// tree but not its message.
    fn is_own(&self) -> bool {
        let tree = self
            .message
            .lines()
            .find_map(|line| line.strip_prefix(TREE_MARK));
        tree == Some(self.tree.sha.as_str())
    }
}

#[derive(Deserialize)]
struct Comparison {
    merge_base_commit: Object,
}

#[derive(Deserialize)]
struct Tree {
    #[serde(rename = "tree")]
    entries: Vec<TreeEntry>,
    #[serde(rename = "truncated")]
    is_truncated: bool,
}

#[derive(Deserialize)]
struct TreeEntry {
    path: String,
    mode: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(rename = "sha")]
    id: String,
}

impl TreeEntry {
    /// Rather than a folder, a link to another file, or another repository.
    fn is_file(&self) -> bool {
        self.kind == "blob" && self.mode != "120000"
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Blob {
    text: Option<String>,
    /// `null` if GitHub can't tell.
    is_binary: Option<bool>,
    is_truncated: bool,
}

#[derive(Deserialize)]
struct Pull {
    number: u64,
    html_url: String,
    state: String,
    merged_at: Option<String>,
    head: Object,
    /// Unknown while GitHub computes it, and in lists.
    #[serde(default)]
    mergeable: Option<bool>,
}

impl Pull {
    fn is_open(&self) -> bool {
        self.state == "open"
    }
}

#[derive(Deserialize)]
struct Merged {
    sha: String,
}

fn alias(i: usize) -> String {
    format!("b{i}")
}

fn contents_request(owner: &str, name: &str, blobs: &[&str]) -> Value {
    let mut params = String::from("$owner: String!, $name: String!");
    let mut fields = String::new();
    let mut variables = Map::new();
    variables.insert("owner".into(), json!(owner));
    variables.insert("name".into(), json!(name));
    for (i, id) in blobs.iter().enumerate() {
        let alias = alias(i);
        let _ = write!(params, ", ${alias}: GitObjectID!");
        let _ = writeln!(
            fields,
            "{alias}: object(oid: ${alias}) {{ ... on Blob {{ text isBinary isTruncated }} }}"
        );
        variables.insert(alias, json!(id));
    }
    json!({
        "query": format!("query Files({params}) {{ repository(owner: $owner, name: $name) {{\n{fields}}} }}"),
        "variables": variables,
    })
}

/// A team folder in a GitHub repository, as a member synchronizes a workspace with it.
pub struct GitHubStorage<'a, T> {
    api: RepositoryApi<'a, T>,
    location: Location,
    /// Where todai commits: only for this workspace, so that two computers of the same user don't share it.
    own_branch: String,
    /// The files of the team folder, by commit: these never change.
    listings: Mutex<HashMap<String, Files>>,
}

impl<'a, T: TokenSource> GitHubStorage<'a, T> {
    /// For the link `link_id` of the account `login`.
    pub fn new(
        github: &'a GitHub,
        tokens: &'a T,
        account: &str,
        location: Location,
        link_id: &str,
    ) -> Self {
        // As in the team's files
        let login = account.to_lowercase();
        let own_branch = format!("todai/{login}/{link_id}");
        Self {
            api: RepositoryApi::new(github, tokens, account, &location.owner, &location.name),
            location,
            own_branch,
            listings: Mutex::default(),
        }
    }

    /// The last commit of the team branch.
    async fn team_head(&self) -> StorageResult<String> {
        self.api.known_head(&self.location.branch).await
    }

    /// The files of the team folder in `commit`: none if it doesn't exist.
    async fn files_at(&self, commit: &str) -> StorageResult<Files> {
        let listings = || self.listings.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(files) = listings().get(commit) {
            return Ok(files.clone());
        }
        let mut tree = Some(commit.to_string());
        for name in &self.location.folder {
            let Some(parent) = &tree else { break };
            let children = self.api.tree(parent, false).await?;
            let found = children
                .entries
                .into_iter()
                .find(|entry| entry.path == *name);
            tree = match found {
                Some(entry) if entry.kind == "tree" => Some(entry.id),
                Some(_) => {
                    return Err(StorageProblem::Other {
                        message: format!("{name} is not a folder"),
                    })
                }
                None if children.is_truncated => {
                    return Err(StorageProblem::Other {
                        message: format!("The folder of {name} has too many files"),
                    })
                }
                None => None,
            };
        }
        let files = match tree {
            Some(tree) => self.api.files(&tree).await?,
            None => Files::new(),
        };
        listings().insert(commit.into(), files.clone());
        Ok(files)
    }

    /// The files `files` of the team folder, by path, with their ID.
    async fn read_files(&self, files: Vec<(String, String)>) -> StorageResult<Vec<StoredFile>> {
        let ids: Vec<&str> = files.iter().map(|(_, id)| id.as_str()).collect();
        let contents = self.api.contents(&ids).await?;
        Ok(files
            .into_iter()
            .map(|(path, revision)| StoredFile {
                path,
                content: contents.get(&revision).cloned().flatten(),
                revision,
            })
            .collect())
    }

    /// The last pull request made from this workspace.
    async fn last_pull(&self) -> StorageResult<Option<Pull>> {
        let head = format!("{}:{}", self.location.owner, self.own_branch);
        let query = [
            ("head", head.as_str()),
            ("base", &self.location.branch),
            ("state", "all"),
            ("sort", "created"),
            ("direction", "desc"),
            ("per_page", "1"),
        ];
        let pulls: Vec<Pull> = self.api.get(&["pulls"], &query).await?;
        Ok(pulls.into_iter().next())
    }

    /// Checks that the repository can have the team's files, which are private.
    async fn check_privacy(&self) -> StorageResult<Repository> {
        let repository = self.api.repository().await?;
        let location = format!("{}/{}", self.location.owner, self.location.name);
        if !repository.full_name.eq_ignore_ascii_case(&location) {
            return Err(StorageProblem::Other {
                message: format!("{location} is now {}", repository.full_name),
            });
        }
        repository.ensure_private()?;
        Ok(repository)
    }

    /// Checks that the user can push to the repository.
    pub async fn check(&self) -> StorageResult<Repository> {
        let repository = self.check_privacy().await?;
        if !repository.can_write() {
            return Err(StorageProblem::AccessRefused {
                location: repository.full_name,
                operation: WRITE.into(),
            });
        }
        Ok(repository)
    }

    /// Adds `changes` to the tree `base`, returning the new one.
    async fn create_tree(&self, base: String, changes: &[Change]) -> StorageResult<String> {
        let mut tree = base;
        for chunk in changes.chunks(MAX_CREATED) {
            let entries: Vec<Value> = chunk
                .iter()
                .map(|change| {
                    let folder = self.location.folder.iter().map(String::as_str);
                    let path: Vec<&str> = folder.chain([change.path.as_str()]).collect();
                    json!({
                        "path": path.join("/"),
                        "mode": "100644",
                        "type": "blob",
                        "content": change.content,
                    })
                })
                .collect();
            let body = json!({ "base_tree": tree, "tree": entries });
            let created: Object = self
                .api
                .change(Method::POST, &["git", "trees"], body)
                .await?;
            tree = created.sha;
        }
        Ok(tree)
    }

    /// Moves todai's branch forward from `known`, its head if it exists, to `commit`. `false` if it moved meanwhile.
    async fn move_branch(&self, known: Option<&str>, commit: &str) -> StorageResult<bool> {
        let answer = match known {
            Some(_) => {
                let body = json!({ "sha": commit, "force": false });
                let path = branch_path("refs", &self.own_branch);
                self.api.send(Method::PATCH, &path, &[], Some(body)).await?
            }
            None => {
                let reference = format!("refs/heads/{}", self.own_branch);
                let body = json!({ "ref": reference, "sha": commit });
                self.api
                    .send(Method::POST, &["git", "refs"], &[], Some(body))
                    .await?
            }
        };
        if answer.is_success() {
            return Ok(true);
        }
        if self.api.head(&self.own_branch).await?.as_deref() != known {
            return Ok(false);
        }
        Err(self.api.refused(&answer, WRITE))
    }

    /// Only tidies up: the pull request is over.
    async fn delete_branch(&self) {
        let path = branch_path("refs", &self.own_branch);
        match self.api.send(Method::DELETE, &path, &[], None).await {
            Ok(answer) if answer.is_success() => {}
            // Some repositories do it themselves
            Ok(answer) => log::info!("Did not delete todai's branch: HTTP {}", answer.status),
            Err(error) => log::warn!("Cannot delete todai's branch: {error}"),
        }
    }

    /// Opens a pull request for todai's branch, or updates the one that's `open`. `None` if there's one meanwhile.
    async fn open_pull(
        &self,
        open: Option<&Pull>,
        title: &str,
        body: &str,
    ) -> StorageResult<Option<Pull>> {
        let mut request = json!({ "title": title, "body": body });
        if let Some(open) = open {
            let path = ["pulls", &open.number.to_string()];
            return self
                .api
                .change(Method::PATCH, &path, request)
                .await
                .map(Some);
        }
        request["head"] = json!(self.own_branch);
        request["base"] = json!(self.location.branch);
        let answer = self
            .api
            .send(Method::POST, &["pulls"], &[], Some(request))
            .await?;
        if answer.status == 422 && self.last_pull().await?.is_some_and(|pull| pull.is_open()) {
            return Ok(None);
        }
        self.api.expect(&answer, WRITE).map(Some)
    }

    /// Merges `pull`, whose last commit is `commit`, made from the team version `team`.
    async fn merge(
        &self,
        pull: &Pull,
        commit: &str,
        team: &str,
        method: &str,
        title: &str,
    ) -> StorageResult<Merge> {
        let number = pull.number.to_string();
        let body = json!({
            "sha": commit,
            "merge_method": method,
            "commit_title": title,
            // Without one, GitHub makes it of other texts.
            "commit_message": COMMIT_MESSAGE,
        });
        let path = ["pulls", &number, "merge"];
        for attempt in 1.. {
            // Asking makes GitHub compute it.
            let pull: Pull = self.api.get(&["pulls", &number], &[]).await?;
            let can_wait = attempt < MERGE_ATTEMPTS;
            if pull.mergeable.is_none() && can_wait {
                tokio::time::sleep(MERGE_WAIT).await;
                continue;
            }
            let answer = self
                .api
                .send(Method::PUT, &path, &[], Some(body.clone()))
                .await?;
            if answer.is_success() {
                let merged: Merged = answer.json().map_err(StorageProblem::from)?;
                return Ok(Merge::Done(merged.sha));
            }
            // A teammate was faster, and todai merges better than git: or it's a rule of the repository.
            let own = self.api.head(&self.own_branch).await?;
            if own.as_deref() != Some(commit) || self.team_head().await? != team {
                return Ok(Merge::Outdated);
            }
            // The pull request doesn't have the last commit of its branch yet
            if answer.status == 409 && can_wait {
                tokio::time::sleep(MERGE_WAIT).await;
                continue;
            }
            let reason = Some(answer.message()).filter(|message| !message.is_empty());
            return Ok(Merge::Refused(
                reason.unwrap_or_else(|| "GitHub refused to merge it".into()),
            ));
        }
        unreachable!("The last attempt always returns")
    }

    /// Asks `reviewers` to review `pull`. Returns why they weren't, as the changes are proposed all the same.
    async fn request_reviews(&self, pull: &Pull, reviewers: &[Login]) -> Option<String> {
        let number = pull.number.to_string();
        let path = ["pulls", &number, "requested_reviewers"];
        let body = json!({ "reviewers": reviewers });
        match self.api.send(Method::POST, &path, &[], Some(body)).await {
            Ok(answer) if answer.is_success() => None,
            Ok(answer) => {
                let reason = Some(answer.message()).filter(|message| !message.is_empty());
                Some(reason.unwrap_or_else(|| "GitHub refused to ask for the reviews".into()))
            }
            Err(problem) => Some(problem.to_string()),
        }
    }

    /// The files where `commit` left the team version.
    async fn origin_of(&self, commit: &str, team: &str) -> StorageResult<Files> {
        let range = format!("{team}...{commit}");
        let comparison: Comparison = self.api.get(&["compare", &range], &[]).await?;
        self.files_at(&comparison.merge_base_commit.sha).await
    }

    /// The last commit that todai made on its branch, from its commit `head`.
    async fn last_own_commit(&self, head: &str) -> StorageResult<String> {
        let mut id = head.to_string();
        for _ in 0..MAX_AMENDING {
            let commit = self.api.commit(&id).await?;
            if commit.is_own() {
                return Ok(id);
            }
            // The first one is what the branch was, also if the team branch was merged into it
            let Some(parent) = commit.parents.into_iter().next() else {
                break;
            };
            id = parent.sha;
        }
        Err(StorageProblem::Other {
            message:
                "todai's commits aren't in its pull request anymore: close it to make another one"
                    .into(),
        })
    }

    /// The new revision of each of `changes`, once merged in `commit`.
    async fn revisions(&self, commit: &str, changes: &[Change]) -> BTreeMap<String, String> {
        match self.files_at(commit).await {
            Ok(mut files) => {
                files.retain(|path, _| changes.iter().any(|change| change.path == *path));
                files
            }
            // The changes are merged all the same: the next pull reads them again.
            Err(error) => {
                log::warn!("Cannot list the files that were just merged: {error}");
                BTreeMap::new()
            }
        }
    }
}

enum Merge {
    /// In this commit of the team branch.
    Done(String),
    /// With GitHub's reason.
    Refused(String),
    Outdated,
}

impl<T: TokenSource> Storage for GitHubStorage<'_, T> {
    fn has_proposals(&self) -> bool {
        true
    }

    async fn list(&self) -> StorageResult<Listing> {
        let version = self.team_head().await?;
        let revisions = self.files_at(&version).await?;
        Ok(Listing { version, revisions })
    }

    async fn read(&self, version: &str, paths: &[String]) -> StorageResult<Vec<StoredFile>> {
        let mut files = self.files_at(version).await?;
        let files = paths.iter().filter_map(|path| files.remove_entry(path));
        self.read_files(files.collect()).await
    }

    async fn proposal(&self) -> StorageResult<Proposal> {
        Ok(match self.last_pull().await? {
            None => Proposal::None,
            Some(pull) if pull.is_open() => Proposal::Open {
                version: pull.head.sha,
                url: pull.html_url,
            },
            Some(pull) if pull.merged_at.is_some() => Proposal::Accepted,
            Some(pull) => Proposal::Rejected { url: pull.html_url },
        })
    }

    async fn amendments(&self, version: &str) -> StorageResult<Vec<Amendment>> {
        let own = self.last_own_commit(version).await?;
        if own == version {
            return Ok(Vec::new());
        }
        let team = self.team_head().await?;
        let (before, own_origin) = (
            self.files_at(&own).await?,
            self.origin_of(&own, &team).await?,
        );
        let (mut files, origin) = (
            self.files_at(version).await?,
            self.origin_of(version, &team).await?,
        );
        files.retain(|path, id| {
            let id = Some(&*id);
            // If someone merged the team branch into it, what comes from there isn't theirs.
            let is_of_team = origin.get(path) == id && own_origin.get(path) == before.get(path);
            before.get(path) != id && !is_of_team
        });
        let before = before
            .into_iter()
            .filter(|(path, _)| files.contains_key(path))
            .collect();
        let before = self.read_files(before).await?.into_iter();
        let mut before: BTreeMap<_, _> = before.map(|file| (file.path, file.content)).collect();
        let files = self
            .read_files(files.into_iter().collect())
            .await?
            .into_iter();
        Ok(files
            .map(|file| Amendment {
                before: before.remove(&file.path).flatten(),
                path: file.path,
                content: file.content,
            })
            .collect())
    }

    async fn publish(&self, publication: &Publication) -> StorageResult<Published> {
        let repository = self.check().await?;
        let open = self.last_pull().await?.filter(Pull::is_open);
        if open.as_ref().map(|pull| &pull.head.sha) != publication.proposal_version.as_ref() {
            return Ok(Published::Outdated);
        }
        // Possibly newer than what the changes are based on, if it doesn't concern their files
        let team = self.team_head().await?;
        let changes = &publication.changes;
        let files = self.files_at(&team).await?;
        let is_current = |change: &Change| files.get(&change.path) == change.revision.as_ref();
        if !changes.iter().all(is_current) {
            return Ok(Published::Outdated);
        }

        if changes.is_empty() {
            // They were all undone: nothing is left to review.
            if let Some(open) = &open {
                let path = ["pulls", &open.number.to_string()];
                let body = json!({ "state": "closed" });
                let _: Pull = self.api.change(Method::PATCH, &path, body).await?;
                self.delete_branch().await;
            }
            return Ok(Published::Merged {
                revisions: BTreeMap::new(),
            });
        }

        let title = title(changes.len());
        let own = self.api.head(&self.own_branch).await?;
        if open.is_some() && own != publication.proposal_version {
            return Ok(Published::Outdated);
        }
        let base = self.api.commit(&team).await?.tree.sha;
        let tree = self.create_tree(base, changes).await?;
        let is_same = match (&open, &own) {
            (Some(_), Some(own)) => {
                let own = self.api.commit(own).await?;
                own.tree.sha == tree && own.parents.iter().any(|parent| parent.sha == team)
            }
            _ => false,
        };
        let commit = match &own {
            Some(own) if is_same => own.clone(),
            own => {
                // From both, so that the branch moves forward, and has nothing left of what isn't in `changes`
                let parents: Vec<&String> = own.iter().chain([&team]).collect();
                let message = format!("{title}\n\n{TREE_MARK}{tree}");
                let body = json!({ "message": message, "tree": tree, "parents": parents });
                let created: Object = self
                    .api
                    .change(Method::POST, &["git", "commits"], body)
                    .await?;
                if !self.move_branch(own.as_deref(), &created.sha).await? {
                    return Ok(Published::Outdated);
                }
                created.sha
            }
        };

        let description = describe(&title, &publication.summary);
        let Some(pull) = self.open_pull(open.as_ref(), &title, &description).await? else {
            return Ok(Published::Outdated);
        };
        let refusal = match publication.mode {
            PublishMode::Propose if publication.reviewers.is_empty() => None,
            PublishMode::Propose => self.request_reviews(&pull, &publication.reviewers).await,
            PublishMode::Merge => {
                let method = repository.merge_method();
                match self.merge(&pull, &commit, &team, method, &title).await? {
                    Merge::Done(merged) => {
                        self.delete_branch().await;
                        let revisions = self.revisions(&merged, changes).await;
                        return Ok(Published::Merged { revisions });
                    }
                    Merge::Outdated => return Ok(Published::Outdated),
                    Merge::Refused(reason) => Some(reason),
                }
            }
        };
        Ok(Published::Proposed {
            url: pull.html_url,
            refusal,
        })
    }
}

const COMMIT_MESSAGE: &str = "Synchronized by todai.";

/// In the message of todai's commits, before the ID of their tree: see `Commit::is_own`.
const TREE_MARK: &str = "Todai-Tree: ";

/// How many commits of other people todai looks through to find its own last one.
const MAX_AMENDING: usize = 100;

/// The title of a pull request, and of its commits: nothing that GitHub could take for a mention or a
/// reference, whoever merges it.
fn title(count: usize) -> String {
    format!("todai: {}", items(count))
}

fn items(count: usize) -> String {
    match count {
        1 => "1 changed item".into(),
        count => format!("{count} changed items"),
    }
}

/// The description of a pull request, in Markdown.
fn describe(title: &str, summary: &[ItemSummary]) -> String {
    let mut description = format!("{title}\n\n");
    for ItemSummary { kind, name, change } in summary.iter().take(MAX_DESCRIBED) {
        let name = inert(name);
        let _ = match change {
            ItemChange::Added => writeln!(description, "- New {kind}: {name}"),
            ItemChange::Deleted => writeln!(description, "- Deleted {kind}: {name}"),
            ItemChange::Restored => writeln!(description, "- Restored {kind}: {name}"),
            ItemChange::Edited(fields) => {
                writeln!(
                    description,
                    "- Edited {kind}: {name} ({})",
                    fields.join(", ")
                )
            }
        };
    }
    if summary.len() > MAX_DESCRIBED {
        let _ = writeln!(description, "- And {} more", summary.len() - MAX_DESCRIBED);
    }
    description
}

/// Invisible, and never the start of a line or of a word.
const WORD_JOINER: char = '\u{2060}';

/// `text` as code, that GitHub can't take for a mention, a reference to an issue, or a keyword closing one. Being code
/// isn't enough: the description may become the message of a commit, where nothing is code.
fn inert(text: &str) -> String {
    let mut inert = String::new();
    let mut previous = [' '; 2];
    for (i, c) in text.trim().chars().enumerate() {
        if i == MAX_NAME {
            inert.push('…');
            break;
        }
        let c = match c {
            // Would end the code
            '`' => '\'',
            c if c.is_whitespace() || c.is_control() => ' ',
            c => c,
        };
        inert.push(c);
        // `@name`, `#12`, `owner/repo#12`, `https://github.com/owner/repo/issues/12`, `GH-12`
        let is_issue = c == '-' && previous.map(|c| c.to_ascii_lowercase()) == ['g', 'h'];
        if matches!(c, '@' | '#' | '/') || is_issue {
            inert.push(WORD_JOINER);
        }
        previous = [previous[1], c];
    }
    if inert.is_empty() {
        inert.push_str("(untitled)");
    }
    format!("`{inert}`")
}

#[cfg(test)]
#[path = "repository_tests.rs"]
mod tests;
