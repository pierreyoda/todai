//! A fake GitHub, for tests: one repository, with its files, commits, branches and pull requests, behind the parts of
//! the API that `repository` uses.
//!
//! As git, it merges what each side changed since their last common commit. It never merges two changes to the same
//! file, as the lines of a team file that tell when it was updated always conflict.

use std::{
    collections::{hash_map::DefaultHasher, BTreeMap, BTreeSet, HashMap},
    hash::{Hash, Hasher},
    sync::{Arc, Mutex, MutexGuard},
};

use serde_json::{json, Value};

use super::{
    repository::{GitHubStorage, Location},
    testing::FakeTokens,
    GitHub,
};
use crate::{
    team::contract::TestTeam,
    testing::{ok, FakeServer, Request, Response},
};

pub const OWNER: &str = "acme";
pub const NAME: &str = "tickets";
/// A name with a slash, as many have.
pub const BRANCH: &str = "teams/main";
pub const FOLDER: &str = "shared/todai";

/// The user of every token, named Mona.
pub const USER_ID: i64 = 583_231;

/// The content of all the files of a commit, by path.
type Files = BTreeMap<String, Vec<u8>>;

#[derive(Clone, Default)]
struct Commit {
    files: Files,
    parents: Vec<String>,
    message: String,
}

#[derive(Clone)]
struct FakePull {
    title: String,
    body: String,
    branch: String,
    /// The last commit of the branch, once closed.
    head: String,
    is_open: bool,
    is_merged: bool,
    /// Who was asked to review it.
    reviewers: Vec<String>,
}

/// Someone who has no access to the repository.
pub const STRANGER: &str = "stranger";
pub const NOT_A_COLLABORATOR: &str = "Reviews may only be requested from collaborators.";

/// How the repository answers.
#[derive(Clone)]
pub struct Settings {
    pub is_private: bool,
    pub is_internal: bool,
    pub can_write: bool,
    pub is_archived: bool,
    pub needs_review: bool,
    pub methods: Vec<&'static str>,
    /// How many times it's asked before it knows whether it can merge.
    pub pending_merges: usize,
    /// The most files listed at once.
    pub max_listed: usize,
    /// The longest text that GraphQL answers.
    pub max_text: usize,
    /// Whether creating a branch is refused.
    pub refuses_branches: bool,
    /// The answer to everything, if set.
    pub down: Option<Response>,
}

#[derive(Default)]
struct Repo {
    commits: HashMap<String, Commit>,
    /// The files and folders of each tree, by ID.
    trees: HashMap<String, Files>,
    blobs: HashMap<String, Vec<u8>>,
    branches: BTreeMap<String, String>,
    pulls: Vec<FakePull>,
    counter: usize,
}

type Hook = Box<dyn FnOnce(&FakeGitHub) + Send>;

/// Shared by all its members.
#[derive(Clone)]
pub struct FakeGitHub {
    repo: Arc<Mutex<Repo>>,
    settings: Arc<Mutex<Settings>>,
    hooks: Arc<Mutex<Vec<(&'static str, Hook)>>>,
    server: Arc<Mutex<Option<FakeServer>>>,
}

fn id(kind: &str, content: impl Hash) -> String {
    let mut hasher = DefaultHasher::new();
    (kind, content).hash(&mut hasher);
    format!("{:040x}", hasher.finish())
}

impl Repo {
    fn blob(&mut self, content: &[u8]) -> String {
        let id = id("blob", content);
        self.blobs.insert(id.clone(), content.into());
        id
    }

    fn tree(&mut self, files: &Files) -> String {
        let id = id("tree", files);
        self.trees.insert(id.clone(), files.clone());
        id
    }

    fn commit(&mut self, files: Files, parents: Vec<String>, message: &str) -> String {
        self.counter += 1;
        let id = id("commit", self.counter);
        self.tree(&files);
        let message = message.into();
        self.commits.insert(
            id.clone(),
            Commit {
                files,
                parents,
                message,
            },
        );
        id
    }

    fn head(&self, branch: &str) -> &str {
        &self.branches[branch]
    }

    /// `commit` and all those before it.
    fn history(&self, commit: &str) -> BTreeSet<String> {
        let mut history = BTreeSet::new();
        let mut next = vec![commit.to_string()];
        while let Some(commit) = next.pop() {
            next.extend(self.commits[&commit].parents.iter().cloned());
            history.insert(commit);
        }
        history
    }

    fn merge_base(&self, a: &str, b: &str) -> String {
        let b = self.history(b);
        let common: Vec<String> = self.history(a).intersection(&b).cloned().collect();
        let is_last = |commit: &&String| {
            let mut others = common.iter().filter(|other| other != commit);
            others.all(|other| !self.history(other).contains(*commit))
        };
        common
            .iter()
            .find(is_last)
            .expect("a common commit")
            .clone()
    }

    /// The files of `ours` with the changes of `theirs`, unless they conflict.
    fn merged(&self, ours: &str, theirs: &str) -> Option<Files> {
        let base = &self.commits[&self.merge_base(ours, theirs)].files;
        let (ours, theirs) = (&self.commits[ours].files, &self.commits[theirs].files);
        let paths: BTreeSet<&String> = [base, ours, theirs]
            .into_iter()
            .flat_map(|files| files.keys())
            .collect();
        let mut merged = Files::new();
        for path in paths {
            let (base, ours, theirs) = (base.get(path), ours.get(path), theirs.get(path));
            let content = match () {
                () if ours == theirs || theirs == base => ours,
                () if ours == base => theirs,
                () => return None,
            };
            if let Some(content) = content {
                merged.insert(path.clone(), content.clone());
            }
        }
        Some(merged)
    }

    fn pull_head(&self, pull: &FakePull) -> String {
        if pull.is_open {
            self.head(&pull.branch).into()
        } else {
            pull.head.clone()
        }
    }

    /// Merges a pull request, returning the new commit of the team branch.
    fn merge_pull(&mut self, index: usize, method: &str, message: &str) -> Option<String> {
        let pull = self.pulls[index].clone();
        let (team, head) = (self.head(BRANCH).to_string(), self.pull_head(&pull));
        let files = self.merged(&team, &head)?;
        let parents = match method {
            "merge" => vec![team, head],
            _ => vec![team],
        };
        let commit = self.commit(files, parents, message);
        self.branches.insert(BRANCH.into(), commit.clone());
        self.close(index);
        self.pulls[index].is_merged = true;
        Some(commit)
    }

    fn close(&mut self, index: usize) {
        self.pulls[index].head = self.pull_head(&self.pulls[index]);
        self.pulls[index].is_open = false;
    }

    fn open_pull(&self, branch: &str) -> Option<usize> {
        self.pulls
            .iter()
            .position(|pull| pull.is_open && pull.branch == branch)
    }

    /// The entries of a tree, as folders if not `is_recursive`.
    fn entries(&mut self, files: &Files, is_recursive: bool) -> Vec<Value> {
        let mut entries = Vec::new();
        let mut folders: BTreeMap<String, Files> = BTreeMap::new();
        for (path, content) in files {
            // Every folder it's in
            for (at, _) in path.match_indices('/') {
                let (folder, rest) = (&path[..at], &path[at + 1..]);
                folders
                    .entry(folder.into())
                    .or_default()
                    .insert(rest.into(), content.clone());
            }
            if is_recursive || !path.contains('/') {
                let sha = self.blob(content);
                entries.push(json!({ "path": path, "mode": "100644", "type": "blob", "sha": sha }));
            }
        }
        for (path, files) in folders {
            if is_recursive || !path.contains('/') {
                let sha = self.tree(&files);
                entries.push(json!({ "path": path, "mode": "040000", "type": "tree", "sha": sha }));
            }
        }
        entries
    }
}

fn answer(status: u16, body: Value) -> Response {
    (status, Vec::new(), body.to_string())
}

fn refused(status: u16, message: &str) -> Response {
    answer(status, json!({ "message": message }))
}

impl FakeGitHub {
    /// With a few files, but no team folder yet.
    pub fn new() -> Self {
        let mut repo = Repo::default();
        let files = [
            ("README.md", "Hello"),
            ("shared/other.json", "{}"),
            ("todai/team.json", "Not here"),
        ];
        let files = files.map(|(path, content)| (path.to_string(), content.into()));
        let first = repo.commit(files.into(), Vec::new(), "First");
        repo.branches.insert(BRANCH.into(), first);
        let settings = Settings {
            is_private: true,
            is_internal: false,
            can_write: true,
            is_archived: false,
            needs_review: false,
            methods: vec!["squash", "merge", "rebase"],
            pending_merges: 0,
            max_listed: usize::MAX,
            max_text: usize::MAX,
            refuses_branches: false,
            down: None,
        };
        let fake = Self {
            repo: Arc::new(Mutex::new(repo)),
            settings: Arc::new(Mutex::new(settings)),
            hooks: Arc::default(),
            server: Arc::default(),
        };
        // It doesn't keep the server itself, which would never be dropped.
        let handler = Self {
            server: Arc::default(),
            ..fake.clone()
        };
        let server = FakeServer::answering(usize::MAX, move |request| handler.answer(request));
        *fake.server.lock().unwrap() = Some(server);
        fake
    }

    fn repo(&self) -> MutexGuard<'_, Repo> {
        self.repo.lock().unwrap()
    }

    pub fn set(&self, change: impl FnOnce(&mut Settings)) {
        change(&mut self.settings.lock().unwrap());
    }

    fn url(&self) -> String {
        self.server.lock().unwrap().as_ref().unwrap().url.clone()
    }

    /// The requests received, in order.
    pub fn requests(&self) -> Vec<Request> {
        self.server.lock().unwrap().as_ref().unwrap().requests()
    }

    /// Those that aren't only reading, as `METHOD path`.
    pub fn changes(&self) -> Vec<String> {
        let requests = self.requests().into_iter();
        requests
            .filter(|request| request.method != "GET" && request.path != "/graphql")
            .map(|request| format!("{} {}", request.method, request.path))
            .collect()
    }

    /// Runs `hook` when the next request whose `METHOD path` contains `request` arrives, before it's answered.
    pub fn during(&self, request: &'static str, hook: impl FnOnce(&Self) + Send + 'static) {
        self.hooks.lock().unwrap().push((request, Box::new(hook)));
    }

    /// The storage as `login` uses it, with the team folder at `folder`.
    pub fn storage(
        &self,
        login: &str,
        branch: &str,
        folder: &str,
    ) -> GitHubStorage<'static, FakeTokens> {
        // Only for the time of a test
        let github = Box::leak(Box::new(GitHub::with_endpoint(&self.url()).unwrap()));
        let tokens = Box::leak(Box::default());
        let location = Location::new(OWNER, NAME, branch, folder).unwrap();
        let link = format!("link-{login}");
        GitHubStorage::new(github, tokens, login, location, &link)
    }

    /// Commits a file to the team branch, as anyone could. `None` deletes it.
    pub fn commit(&self, path: &str, content: Option<&[u8]>) {
        self.commit_to(BRANCH, path, content);
    }

    fn commit_to(&self, branch: &str, path: &str, content: Option<&[u8]>) {
        let mut repo = self.repo();
        let head = repo.head(branch).to_string();
        let mut files = repo.commits[&head].files.clone();
        match content {
            Some(content) => files.insert(path.into(), content.into()),
            None => files.remove(path),
        };
        let commit = repo.commit(files, vec![head], "By hand");
        repo.branches.insert(branch.into(), commit);
    }

    /// Merges the team branch into the branch of `login`, as the button of its pull request does.
    pub fn update_branch(&self, login: &str) {
        let mut repo = self.repo();
        let branch = own_branch(login);
        let (own, team) = (
            repo.head(&branch).to_string(),
            repo.head(BRANCH).to_string(),
        );
        let files = repo.merged(&own, &team).expect("no conflict");
        let commit = repo.commit(files, vec![own, team], "Merge branch");
        repo.branches.insert(branch, commit);
    }

    /// Changes the last commit of the branch of `login` instead of adding one, which is then forced.
    pub fn rewrite(&self, login: &str, path: &str, content: &str) {
        let mut repo = self.repo();
        let branch = own_branch(login);
        let mut last = repo.commits[repo.head(&branch)].clone();
        last.files
            .insert(format!("{FOLDER}/{path}"), content.into());
        let commit = repo.commit(last.files, last.parents, &last.message);
        repo.branches.insert(branch, commit);
    }

    /// Merges all the open pull requests.
    pub fn accept_all(&self) {
        let mut repo = self.repo();
        for index in 0..repo.pulls.len() {
            if repo.pulls[index].is_open {
                repo.merge_pull(index, "squash", "Merged")
                    .expect("no conflict");
            }
        }
    }

    /// Removes all the commits.
    pub fn clear(&self) {
        self.repo().branches.clear();
    }

    /// The client that asks it.
    pub fn client(&self) -> GitHub {
        GitHub::with_endpoint(&self.url()).unwrap()
    }

    /// The files of `branch`, all of them.
    pub fn files(&self, branch: &str) -> BTreeMap<String, String> {
        let repo = self.repo();
        let files = repo.commits[repo.head(branch)].files.iter();
        files
            .map(|(path, content)| (path.clone(), String::from_utf8_lossy(content).into()))
            .collect()
    }

    /// The messages of the commits of `branch`, the last one first, along its first parents. Without todai's mark.
    pub fn messages(&self, branch: &str) -> Vec<String> {
        let repo = self.repo();
        let mut messages = Vec::new();
        let mut next = Some(repo.head(branch).to_string());
        while let Some(commit) = next {
            let commit = &repo.commits[&commit];
            let (title, details) = commit
                .message
                .split_once("\n\n")
                .unwrap_or((&commit.message, ""));
            let is_marked = details.starts_with("Todai-Tree: ");
            messages.push(if is_marked {
                title.into()
            } else {
                commit.message.clone()
            });
            next = commit.parents.first().cloned();
        }
        messages
    }

    pub fn head(&self, branch: &str) -> String {
        self.repo().head(branch).into()
    }

    /// Whether `commit` is still in the history of `branch`.
    pub fn has(&self, branch: &str, commit: &str) -> bool {
        let repo = self.repo();
        repo.history(repo.head(branch)).contains(commit)
    }

    /// Who was asked to review the last pull request.
    pub fn reviewers(&self) -> Vec<String> {
        let repo = self.repo();
        repo.pulls.last().unwrap().reviewers.clone()
    }

    pub fn branches(&self) -> Vec<String> {
        self.repo().branches.keys().cloned().collect()
    }

    /// The title and the description of each pull request.
    pub fn pulls(&self) -> Vec<(String, String)> {
        let pulls = self.repo().pulls.clone().into_iter();
        pulls.map(|pull| (pull.title, pull.body)).collect()
    }

    fn answer(&self, request: &Request) -> Response {
        let line = format!("{} {}", request.method, request.path);
        let hook = {
            let mut hooks = self.hooks.lock().unwrap();
            let index = hooks.iter().position(|(part, _)| line.contains(part));
            index.map(|index| hooks.remove(index).1)
        };
        if let Some(hook) = hook {
            hook(self);
        }
        let settings = self.settings.lock().unwrap().clone();
        if let Some(down) = settings.down {
            return down;
        }
        let body: Value = serde_json::from_str(&request.body).unwrap_or_default();
        let (path, query) = request.path.split_once('?').unwrap_or((&request.path, ""));
        if path == "/graphql" {
            return self.graphql(&body, &settings);
        }
        if path == "/user" {
            return ok(json!({ "login": "Octocat", "id": USER_ID, "name": "Mona" }).to_string());
        }
        let repository = format!("/repos/{OWNER}/{NAME}");
        let Some(path) = path.strip_prefix(&repository) else {
            return refused(404, "Not Found");
        };
        if request.method != "GET" && !settings.can_write {
            return refused(403, "Must have write access");
        }
        self.rest(request, path, query, &body, &settings)
    }

    fn graphql(&self, body: &Value, settings: &Settings) -> Response {
        let repo = self.repo();
        let variables = body["variables"].as_object().unwrap();
        let mut objects = serde_json::Map::new();
        for (name, id) in variables {
            let Some(blob) = id.as_str().and_then(|id| repo.blobs.get(id)) else {
                continue;
            };
            let text = String::from_utf8(blob.clone()).ok();
            let is_binary = text.is_none();
            let is_truncated = blob.len() > settings.max_text;
            let text = text.map(|text| text.chars().take(settings.max_text).collect::<String>());
            let object =
                json!({ "text": text, "isBinary": is_binary, "isTruncated": is_truncated });
            objects.insert(name.clone(), object);
        }
        ok(json!({ "data": { "repository": objects } }).to_string())
    }

    fn rest(
        &self,
        request: &Request,
        path: &str,
        query: &str,
        body: &Value,
        settings: &Settings,
    ) -> Response {
        let mut repo = self.repo();
        let repo = &mut *repo;
        let text = |field: &str| body[field].as_str().unwrap_or_default().to_string();
        let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
        match (request.method.as_str(), parts.as_slice()) {
            ("GET", [""]) => ok(json!({
                "full_name": format!("{OWNER}/{NAME}"),
                "private": settings.is_private,
                "visibility": match settings {
                    Settings { is_internal: true, .. } => "internal",
                    Settings { is_private: true, .. } => "private",
                    _ => "public",
                },
                "archived": settings.is_archived,
                "default_branch": BRANCH,
                "permissions": { "admin": false, "push": settings.can_write, "pull": true },
                "allow_squash_merge": settings.methods.contains(&"squash"),
                "allow_merge_commit": settings.methods.contains(&"merge"),
                "allow_rebase_merge": settings.methods.contains(&"rebase"),
            })
            .to_string()),
            ("GET", ["git", "ref", "heads", branch @ ..]) => {
                match repo.branches.get(&branch.join("/")) {
                    Some(commit) => answer(200, json!({ "object": { "sha": commit } })),
                    None if repo.branches.is_empty() => refused(409, "Git Repository is empty."),
                    None => refused(404, "Not Found"),
                }
            }
            ("POST", ["git", "refs"]) => {
                let reference = text("ref");
                let branch = reference
                    .strip_prefix("refs/heads/")
                    .expect("a branch")
                    .to_string();
                if repo.branches.contains_key(&branch) {
                    return refused(422, "Reference already exists");
                }
                if settings.refuses_branches {
                    return refused(422, "Repository rule violations found");
                }
                repo.branches.insert(branch, text("sha"));
                answer(201, json!({ "object": { "sha": text("sha") } }))
            }
            ("PATCH", ["git", "refs", "heads", branch @ ..]) => {
                assert_eq!(body["force"], json!(false), "Never forced");
                let branch = branch.join("/");
                assert_ne!(branch, BRANCH, "Never directly");
                let Some(head) = repo.branches.get(&branch) else {
                    return refused(422, "Reference does not exist");
                };
                if !repo.history(&text("sha")).contains(head) {
                    return refused(422, "Update is not a fast forward");
                }
                repo.branches.insert(branch, text("sha"));
                answer(200, json!({ "object": { "sha": text("sha") } }))
            }
            ("DELETE", ["git", "refs", "heads", branch @ ..]) => {
                let branch = branch.join("/");
                assert_ne!(branch, BRANCH);
                if let Some(index) = repo.open_pull(&branch) {
                    repo.close(index);
                }
                match repo.branches.remove(&branch) {
                    Some(_) => (204, Vec::new(), String::new()),
                    None => refused(422, "Reference does not exist"),
                }
            }
            ("GET", ["git", "commits", commit]) => {
                let commit = repo.commits[*commit].clone();
                let parents: Vec<Value> = commit
                    .parents
                    .iter()
                    .map(|sha| json!({ "sha": sha }))
                    .collect();
                let tree = repo.tree(&commit.files);
                answer(
                    200,
                    json!({ "message": commit.message, "tree": { "sha": tree }, "parents": parents }),
                )
            }
            ("POST", ["git", "commits"]) => {
                let files = repo.trees[&text("tree")].clone();
                let parents: Vec<String> = serde_json::from_value(body["parents"].clone()).unwrap();
                assert!(parents
                    .iter()
                    .all(|parent| repo.commits.contains_key(parent)));
                let commit = repo.commit(files, parents, &text("message"));
                answer(201, json!({ "sha": commit }))
            }
            ("GET", ["git", "trees", tree]) => {
                // GitHub accepts the ID of a commit, and answers with it
                let files = match repo.commits.get(*tree) {
                    Some(commit) => commit.files.clone(),
                    None => repo.trees[*tree].clone(),
                };
                let is_recursive = query.contains("recursive");
                let mut entries = repo.entries(&files, is_recursive);
                let is_truncated = is_recursive && entries.len() > settings.max_listed;
                entries.truncate(settings.max_listed);
                answer(
                    200,
                    json!({ "sha": tree, "tree": entries, "truncated": is_truncated }),
                )
            }
            ("POST", ["git", "trees"]) => {
                // Only the ID of a tree is documented
                let mut files = repo.trees[&text("base_tree")].clone();
                for entry in body["tree"].as_array().unwrap() {
                    let content = entry["content"].as_str().unwrap();
                    files.insert(entry["path"].as_str().unwrap().into(), content.into());
                }
                answer(201, json!({ "sha": repo.tree(&files) }))
            }
            ("GET", ["git", "blobs", blob]) => {
                // Not read as text by the fake server's strings, but the tests only need text here
                let content = repo.blobs[*blob].clone();
                ok(String::from_utf8(content).unwrap())
            }
            ("GET", ["compare", range]) => {
                let (base, head) = range.split_once("...").unwrap();
                answer(
                    200,
                    json!({ "merge_base_commit": { "sha": repo.merge_base(base, head) } }),
                )
            }
            ("GET", ["pulls"]) => {
                let query: HashMap<_, _> = url::form_urlencoded::parse(query.as_bytes()).collect();
                assert_eq!((&*query["state"], &*query["base"]), ("all", BRANCH));
                let (owner, branch) = query["head"].split_once(':').unwrap();
                assert_eq!(owner, OWNER);
                let last = repo.pulls.iter().rposition(|pull| pull.branch == branch);
                let pulls: Vec<Value> = last
                    .iter()
                    .map(|index| pull(repo, *index, settings))
                    .collect();
                answer(200, json!(pulls))
            }
            ("POST", ["pulls"]) => {
                assert_eq!(text("base"), BRANCH);
                let branch = text("head");
                if repo.open_pull(&branch).is_some() {
                    return refused(422, "Validation Failed");
                }
                repo.pulls.push(FakePull {
                    title: text("title"),
                    body: text("body"),
                    head: String::new(),
                    branch,
                    is_open: true,
                    is_merged: false,
                    reviewers: Vec::new(),
                });
                answer(201, pull(repo, repo.pulls.len() - 1, settings))
            }
            ("GET", ["pulls", number]) => {
                let pull = pull(repo, index(number), settings);
                self.set(|settings| {
                    settings.pending_merges = settings.pending_merges.saturating_sub(1);
                });
                answer(200, pull)
            }
            ("POST", ["pulls", number, "requested_reviewers"]) => {
                let index = index(number);
                let asked: Vec<String> = serde_json::from_value(body["reviewers"].clone()).unwrap();
                if asked.iter().any(|login| login == STRANGER) {
                    return refused(422, NOT_A_COLLABORATOR);
                }
                repo.pulls[index].reviewers = asked;
                answer(201, pull(repo, index, settings))
            }
            ("PATCH", ["pulls", number]) => {
                let index = index(number);
                if body["state"] == json!("closed") {
                    repo.close(index);
                }
                for (field, value) in [("title", text("title")), ("body", text("body"))] {
                    if body.get(field).is_some() {
                        let pull = &mut repo.pulls[index];
                        *(if field == "title" {
                            &mut pull.title
                        } else {
                            &mut pull.body
                        }) = value;
                    }
                }
                answer(200, pull(repo, index, settings))
            }
            ("PUT", ["pulls", number, "merge"]) => {
                let index = index(number);
                assert!(repo.pulls[index].is_open);
                let method = text("merge_method");
                if text("sha") != repo.pull_head(&repo.pulls[index]) {
                    return refused(
                        409,
                        "Head branch was modified. Review and try the merge again.",
                    );
                }
                if !settings.methods.contains(&method.as_str()) {
                    return refused(405, "This merge method is not allowed on this repository.");
                }
                if settings.needs_review {
                    return refused(405, "At least 1 approving review is required.");
                }
                if settings.pending_merges > 0 {
                    return refused(405, "Pull Request is not mergeable");
                }
                let message = format!("{}\n\n{}", text("commit_title"), text("commit_message"));
                match repo.merge_pull(index, &method, &message) {
                    Some(commit) => answer(200, json!({ "sha": commit, "merged": true })),
                    None => refused(405, "Pull Request is not mergeable"),
                }
            }
            (method, path) => panic!("Unexpected request: {method} {path:?}"),
        }
    }
}

fn index(number: &str) -> usize {
    number.parse::<usize>().unwrap() - 1
}

fn pull(repo: &Repo, index: usize, settings: &Settings) -> Value {
    let pull = &repo.pulls[index];
    let number = index + 1;
    let head = repo.pull_head(pull);
    let mergeable =
        (settings.pending_merges == 0).then(|| repo.merged(repo.head(BRANCH), &head).is_some());
    json!({
        "number": number,
        "html_url": format!("https://github.com/{OWNER}/{NAME}/pull/{number}"),
        "state": if pull.is_open { "open" } else { "closed" },
        "merged_at": pull.is_merged.then_some("2026-12-22T00:00:00Z"),
        "head": { "sha": head },
        "mergeable": mergeable,
    })
}

/// What happens to the pull requests on GitHub.
impl TestTeam for FakeGitHub {
    type Member = GitHubStorage<'static, FakeTokens>;

    fn member(&self, login: &str) -> Self::Member {
        self.storage(login, BRANCH, FOLDER)
    }

    /// Someone merges it from its page, and leaves its branch.
    fn accept(&self, login: &str) {
        let mut repo = self.repo();
        let index = repo
            .open_pull(&own_branch(login))
            .expect("an open pull request");
        let message = repo.pulls[index].title.clone();
        repo.merge_pull(index, "squash", &message)
            .expect("no conflict");
    }

    fn reject(&self, login: &str) {
        let mut repo = self.repo();
        let index = repo
            .open_pull(&own_branch(login))
            .expect("an open pull request");
        repo.close(index);
    }

    fn amend(&self, login: &str, path: &str, content: &str) {
        self.commit_to(
            &own_branch(login),
            &format!("{FOLDER}/{path}"),
            Some(content.as_bytes()),
        );
    }

    fn require_reviews(&self) -> bool {
        self.set(|settings| settings.needs_review = true);
        true
    }
}

/// The branch of the storage made by `member`.
pub fn own_branch(login: &str) -> String {
    format!("todai/{login}/link-{login}")
}
