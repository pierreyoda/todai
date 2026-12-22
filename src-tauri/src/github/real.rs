//! A repository of the real GitHub, for the tests that check what `fake` only imitates.
//!
//! They write to it, and leave their branches and pull requests there: it's only for them. They are ignored by default.
//! To run them, with the active account of the GitHub CLI and a private repository that has a first commit:
//!
//! ```sh
//! TODAI_TEST_REPOSITORY=owner/name cargo test real_repository -- --ignored --nocapture
//! ```

use std::{io::Write, process::Stdio, time::Duration};

use serde_json::{json, Value};
use uuid::Uuid;

use super::{
    client::{GitHub, TokenSource},
    repository::{GitHubStorage, Location},
};
use crate::{integrations::IntegrationProblem, team::contract::TestTeam};

const FOLDER: &str = "shared/todai";

/// How many times to ask again for what GitHub takes a while to do, and how long to wait in between.
const ATTEMPTS: usize = 20;
const WAIT: Duration = Duration::from_millis(500);

/// The token of the GitHub CLI's active account, whoever it's asked for: one account plays all the members.
pub struct ActiveAccount;

impl TokenSource for ActiveAccount {
    async fn token(&self, _login: &str) -> Result<String, IntegrationProblem> {
        let output = std::process::Command::new("gh")
            .args(["auth", "token", "--hostname", "github.com"])
            .output()
            .expect("gh is installed");
        assert!(output.status.success(), "gh is signed in");
        Ok(String::from_utf8(output.stdout).unwrap().trim().into())
    }
}

/// A new team folder, on a branch of its own.
pub struct RealGitHub {
    owner: String,
    name: String,
    /// The team branch.
    branch: String,
    /// Makes the branches of todai unique to this team.
    id: String,
}

impl RealGitHub {
    pub fn new() -> Self {
        let repository = std::env::var("TODAI_TEST_REPOSITORY")
            .expect("TODAI_TEST_REPOSITORY is the repository to write to, as owner/name");
        let (owner, name) = repository.split_once('/').expect("owner/name");
        let id = Uuid::now_v7().simple().to_string();
        let github = Self {
            owner: owner.into(),
            name: name.into(),
            branch: format!("check/{id}"),
            id,
        };
        let main = github.api("GET", "", None).unwrap()["default_branch"].clone();
        let head = github.head(main.as_str().unwrap());
        github.create_branch(&head);
        github
    }

    fn create_branch(&self, head: &str) {
        let reference = format!("refs/heads/{}", self.branch);
        let body = json!({ "ref": reference, "sha": head });
        self.api("POST", "/git/refs", Some(body)).unwrap();
    }

    /// Asks `path` of the repository to GitHub, otherwise than todai does. An error is GitHub's message.
    fn api(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        let url = format!("repos/{}/{}{path}", self.owner, self.name);
        let mut command = std::process::Command::new("gh");
        command.args(["api", "--method", method, &url]);
        if body.is_some() {
            command.args(["--input", "-"]);
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("gh is installed");
        let mut stdin = child.stdin.take().unwrap();
        if let Some(body) = body {
            stdin.write_all(body.to_string().as_bytes()).unwrap();
        }
        drop(stdin);
        let output = child.wait_with_output().unwrap();
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().into());
        }
        Ok(serde_json::from_slice(&output.stdout).unwrap_or_default())
    }

    fn head(&self, branch: &str) -> String {
        let reference = self
            .api("GET", &format!("/git/ref/heads/{branch}"), None)
            .unwrap();
        reference["object"]["sha"].as_str().unwrap().into()
    }

    /// Commits a file of the team folder to `branch`.
    fn commit_to(&self, branch: &str, path: &str, content: &str) -> String {
        let post = |path: &str, body| {
            let created = self.api("POST", path, Some(body)).unwrap();
            created["sha"].as_str().unwrap().to_string()
        };
        let head = self.head(branch);
        let parent = self
            .api("GET", &format!("/git/commits/{head}"), None)
            .unwrap();
        let path = format!("{FOLDER}/{path}");
        let entry = json!({ "path": path, "mode": "100644", "type": "blob", "content": content });
        let tree = post(
            "/git/trees",
            json!({ "base_tree": parent["tree"]["sha"], "tree": [entry] }),
        );
        let commit = post(
            "/git/commits",
            json!({ "message": "By someone", "tree": tree, "parents": [head] }),
        );
        let body = json!({ "sha": commit, "force": false });
        self.api("PATCH", &format!("/git/refs/heads/{branch}"), Some(body))
            .unwrap();
        commit
    }

    /// Commits a file of the team folder to the team branch, as anyone could.
    pub fn commit(&self, path: &str, content: &str) {
        self.commit_to(&self.branch, path, content);
    }

    fn link(&self, login: &str) -> String {
        format!("{}-{login}", self.id)
    }

    fn own_branch(&self, login: &str) -> String {
        format!("todai/{login}/{}", self.link(login))
    }

    /// The last pull request of `login`.
    pub fn pull(&self, login: &str) -> Value {
        let head = format!("{}:{}", self.owner, self.own_branch(login));
        let pulls = self
            .api("GET", &format!("/pulls?state=all&head={head}"), None)
            .unwrap();
        pulls[0].clone()
    }

    /// How GitHub shows `text`, in Markdown, in this repository.
    pub fn render(&self, text: &str) -> String {
        let context = format!("{}/{}", self.owner, self.name);
        let output = std::process::Command::new("gh")
            .args(["api", "markdown", "-f", "mode=gfm"])
            .args(["-f", &format!("context={context}")])
            .args(["-f", &format!("text={text}")])
            .output()
            .unwrap();
        String::from_utf8(output.stdout).unwrap()
    }
}

/// Calls `ask` until it gives something.
fn wait_for<R>(what: &str, ask: impl Fn() -> Option<R>) -> R {
    for _ in 0..ATTEMPTS {
        if let Some(answer) = ask() {
            return answer;
        }
        std::thread::sleep(WAIT);
    }
    panic!("GitHub takes too long: {what}")
}

impl TestTeam for RealGitHub {
    type Member = GitHubStorage<'static, ActiveAccount>;

    fn member(&self, login: &str) -> Self::Member {
        // Only for the time of a test
        let github = Box::leak(Box::new(GitHub::new().unwrap()));
        let location = Location::new(&self.owner, &self.name, &self.branch, FOLDER).unwrap();
        GitHubStorage::new(github, &ActiveAccount, login, location, &self.link(login))
    }

    fn accept(&self, login: &str) {
        let number = self.pull(login)["number"].clone();
        let body = json!({ "merge_method": "squash" });
        wait_for("merging", || {
            self.api("PUT", &format!("/pulls/{number}/merge"), Some(body.clone()))
                .ok()
        });
    }

    fn reject(&self, login: &str) {
        let number = self.pull(login)["number"].clone();
        let body = json!({ "state": "closed" });
        self.api("PATCH", &format!("/pulls/{number}"), Some(body))
            .unwrap();
    }

    fn amend(&self, login: &str, path: &str, content: &str) {
        let commit = self.commit_to(&self.own_branch(login), path, content);
        wait_for("updating the pull request", || {
            (self.pull(login)["head"]["sha"] == *commit).then_some(())
        });
    }

    /// Private repositories only have rules on GitHub's paid plans.
    fn require_reviews(&self) -> bool {
        let branch = self.branch.replace('/', "%2F");
        let rule = json!({
            "required_status_checks": null,
            "restrictions": null,
            // Else, it isn't one for the owner of the repository
            "enforce_admins": true,
            "required_pull_request_reviews": { "required_approving_review_count": 1 },
        });
        match self.api("PUT", &format!("/branches/{branch}/protection"), Some(rule)) {
            Ok(_) => true,
            Err(message) => {
                println!("NOT CHECKED, required reviews: {message}");
                false
            }
        }
    }
}
