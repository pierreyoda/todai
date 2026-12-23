use std::{
    fs,
    path::{Path, PathBuf},
};

use jiff::Timestamp;
use rusqlite::Connection;
use serde::Serialize;
use tauri::State;
use uuid::Uuid;

use crate::{
    backups,
    commands::workspaces::open_and_activate,
    database::models::DbWorkspace,
    errors::{Result, TodaiError},
    gh::GhFinder,
    github::{
        repository::{FoundTeam, GitHubStorage, RepositoryApi},
        GitHub, TokenSource,
    },
    integrations::Provider,
    models::app::Workspace,
    state::{AppState, DbGuard},
    team::{
        files::{Login, Member, Moment, TeamFile, TeamInfo, TeamPath, FORMAT_VERSION},
        links::{self, FolderContent, LocatedLink, TeamLocation},
        records::Records,
        storage::{PublishMode, StorageProblem},
        store,
        sync::{
            self, DescribedConflict, PreviewedChange, PullOutcome, PushOutcome, Side, SyncStatus,
            TeamLink, TEAM_PATH,
        },
    },
    workspaces,
};

/// The team that the active workspace is shared with.
#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    pub name: String,
    pub location: TeamLocation,
    /// The GitHub username that the team knows the user by, in lowercase: the synchronization stops while the workspace
    /// is connected to another account.
    pub login: Login,
    /// The pull request that creates the team, until a pull finds it merged: nobody can join in the meantime.
    pub creation_url: Option<String>,
}

/// The team of the active workspace: none if it's local, or if no workspace is active.
#[tauri::command]
pub async fn get_team(state: State<'_, AppState>) -> Result<Option<Team>> {
    team(&state)
}

fn team(state: &AppState) -> Result<Option<Team>> {
    let app_db = state.app_db();
    let Some(LocatedLink { link, location }) = active_link(&app_db)? else {
        return Ok(None);
    };
    let creation_url = if state.has_db() {
        let records = Records::load(&*state.db()?, &link.id)?;
        let is_created = records
            .files
            .get(TEAM_PATH)
            .is_some_and(|file| file.base.is_some());
        records.open_url().filter(|_| !is_created)
    } else {
        None
    };
    Ok(Some(Team {
        name: link.team.name,
        location,
        login: link.member.login,
        creation_url,
    }))
}

/// The members of the team of the active workspace, by username, as of the last pull: none if it's local.
#[tauri::command]
pub async fn list_team_members(state: State<'_, AppState>) -> Result<Vec<Member>> {
    members(&state)
}

pub(super) fn members(state: &AppState) -> Result<Vec<Member>> {
    if active_link(&state.app_db())?.is_none() {
        // It may still have some, e.g. if it comes from a backup
        return Ok(Vec::new());
    }
    store::members(&*state.db()?)
}

/// What the first push of the active workspace would share.
#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SharedScope {
    pub tickets: i64,
    pub sprints: i64,
    pub chantiers: i64,
    pub tags: i64,
}

#[tauri::command]
pub async fn get_shared_scope(state: State<'_, AppState>) -> Result<SharedScope> {
    shared_scope(&*state.db()?)
}

fn shared_scope(db: &Connection) -> Result<SharedScope> {
    let count = |items: &str| -> Result<i64> {
        let sql = format!("SELECT COUNT(*) FROM {items} deleted_at IS NULL");
        Ok(db.query_row(&sql, [], |row| row.get(0))?)
    };
    Ok(SharedScope {
        tickets: count("tickets WHERE")?,
        sprints: count("sprints WHERE")?,
        chantiers: count("chantiers WHERE dismissed_at IS NULL AND")?,
        tags: count("tags WHERE")?,
    })
}

/// A repository that can have a team folder.
#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TeamRepository {
    pub owner: String,
    pub name: String,
    /// The one asked for, or else its default one.
    pub branch: String,
    /// Whether all the members of the company that owns it can read it.
    pub is_internal: bool,
    /// Whether the user can push to it, which they need to be in a team.
    pub can_write: bool,
    /// Its team folders on this branch.
    pub teams: Vec<FoundTeam>,
    /// Whether it has too many files to find all its team folders.
    pub has_more: bool,
}

/// Checks that `repository`, its URL or `owner/name`, can have a team folder on `branch`, by default its default one,
/// with the GitHub account of the active workspace. Fails if it's public, empty, or can't be read.
#[tauri::command]
pub async fn check_team_repository(
    state: State<'_, AppState>,
    finder: State<'_, GhFinder>,
    github: State<'_, GitHub>,
    repository: String,
    branch: Option<String>,
) -> Result<TeamRepository> {
    check_repository(&state, &*finder, &github, &repository, branch).await
}

async fn check_repository(
    state: &AppState,
    tokens: &impl TokenSource,
    github: &GitHub,
    repository: &str,
    branch: Option<String>,
) -> Result<TeamRepository> {
    let (owner, name) = parse_repository(repository).ok_or_else(|| {
        TodaiError::CommandError(
            "This isn't a GitHub repository: enter its URL, or its owner and name (owner/name)"
                .into(),
        )
    })?;
    let (_, login) = connected_workspace(state)?;
    let found = RepositoryApi::new(github, tokens, &login, &owner, &name)
        .repository()
        .await?;
    found.ensure_private()?;
    // Its current ones, if it was renamed
    let (owner, name) = match found.full_name.split_once('/') {
        Some((owner, name)) => (owner.to_string(), name.to_string()),
        None => (owner, name),
    };
    let branch = branch
        .map(|branch| branch.trim().to_string())
        .filter(|branch| !branch.is_empty())
        .unwrap_or_else(|| found.default_branch.clone());
    let api = RepositoryApi::new(github, tokens, &login, &owner, &name);
    let teams = api.find_teams(&branch).await?;
    Ok(TeamRepository {
        is_internal: found.is_internal(),
        can_write: found.can_write(),
        teams: teams.teams,
        has_more: !teams.is_complete,
        owner,
        name,
        branch,
    })
}

/// The owner and the name of the repository `text`: `owner/name`, or any of its URLs.
fn parse_repository(text: &str) -> Option<(String, String)> {
    let text = text.trim();
    let path = [
        "https://github.com/",
        "http://github.com/",
        "github.com/",
        "git@github.com:",
    ]
    .into_iter()
    .find_map(|start| text.strip_prefix(start));
    let is_url = path.is_some();
    let mut parts = path.unwrap_or(text).trim_end_matches('/').split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    let name = name.strip_suffix(".git").unwrap_or(name);
    // A URL can be the one of a page of the repository
    if !is_url && parts.next().is_some() {
        return None;
    }
    let is_name = |name: &str| {
        !matches!(name, "" | "." | "..")
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    (is_name(owner) && is_name(name)).then(|| (owner.into(), name.into()))
}

/// What became of the pull request that creates a team.
#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TeamCreation {
    /// The pull request, if it's still to be merged.
    pub url: Option<String>,
    /// Why it wasn't merged, if that's what was asked.
    pub refusal: Option<String>,
}

/// Shares the active workspace with a new team named `name`, in the folder at `location`, which must not have one yet.
///
/// Publishes the team with only the user in it, as a pull request that's merged at once if `merge`: their tickets are
/// only shared by their first push.
#[tauri::command]
pub async fn create_team(
    state: State<'_, AppState>,
    finder: State<'_, GhFinder>,
    github: State<'_, GitHub>,
    name: String,
    location: TeamLocation,
    merge: bool,
) -> Result<TeamCreation> {
    let mode = if merge {
        PublishMode::Merge
    } else {
        PublishMode::Propose
    };
    create(&state, &*finder, &github, &name, location, mode).await
}

async fn create(
    state: &AppState,
    tokens: &impl TokenSource,
    github: &GitHub,
    name: &str,
    location: TeamLocation,
    mode: PublishMode,
) -> Result<TeamCreation> {
    let team = new_team(name)?;
    let (workspace, login) = connected_workspace(state)?;
    ensure_local(&state.app_db(), &workspace)?;
    let link = TeamLink {
        id: Uuid::now_v7().to_string(),
        workspace_id: workspace.id,
        member: member(state, tokens, github, &login).await?,
        team,
    };
    let storage = open_storage(github, tokens, &login, &link, &location);
    storage.check().await?;
    match links::look_into(&storage).await? {
        FolderContent::Free => {}
        FolderContent::Team(team) => {
            return Err(TodaiError::CommandError(format!(
                "This folder is already the one of the team {:?}: join it instead",
                team.name
            )))
        }
        FolderContent::Leftovers => {
            return Err(TodaiError::CommandError(
                "This folder has the files of a team, but not its team.json: choose another one"
                    .into(),
            ))
        }
    }

    {
        let app_db = state.app_db();
        let (workspace, db) = still_active(state, &app_db, &link.workspace_id)?;
        links::check_account(&link, workspace.github_login.as_deref())?;
        ensure_local(&app_db, &workspace)?;
        // Those of a former team aren't in this one
        store::reset_team(&db, &link.member)?;
        let located = LocatedLink {
            link: link.clone(),
            location,
        };
        links::insert(&app_db, &located)?;
    }
    match sync::push_team(state, &link, &storage, mode).await {
        Ok(outcome) => {
            log::info!("Created the team {:?}", link.team.name);
            let (url, refusal) = match outcome {
                PushOutcome::Proposed { url, refusal, .. } => (Some(url), refusal),
                _ => (None, None),
            };
            Ok(TeamCreation { url, refusal })
        }
        Err(error) => {
            // Still local, to try again. Not if it was published: it's then the change of something here that failed.
            if matches!(error, TodaiError::Storage(_)) {
                links::remove(&state.app_db(), &link.workspace_id)?;
            }
            Err(error)
        }
    }
}

/// Joins the team whose folder is at `location`: creates a workspace named `name`, with a new database at `path` (see
/// `create_workspace`), pulls the team into it, and switches to it. It uses the GitHub account of the active workspace.
///
/// Creates nothing if it fails. The first push then adds the user to the team.
#[tauri::command]
pub async fn join_team(
    state: State<'_, AppState>,
    finder: State<'_, GhFinder>,
    github: State<'_, GitHub>,
    name: String,
    path: PathBuf,
    location: TeamLocation,
) -> Result<Workspace> {
    join(&state, &*finder, &github, &name, &path, location).await
}

async fn join(
    state: &AppState,
    tokens: &impl TokenSource,
    github: &GitHub,
    name: &str,
    path: &Path,
    location: TeamLocation,
) -> Result<Workspace> {
    // Before the requests: they can be long
    workspaces::validate_name(name)?;
    backups::ensure_outside(state.backups_dir(), path)?;
    let (_, login) = connected_workspace(state)?;
    let mut link = TeamLink {
        id: Uuid::now_v7().to_string(),
        // Once it's created
        workspace_id: String::new(),
        member: member(state, tokens, github, &login).await?,
        team: new_team("-")?,
    };
    let storage = open_storage(github, tokens, &login, &link, &location);
    storage.check().await?;
    link.team = match links::look_into(&storage).await? {
        FolderContent::Team(team) => team,
        FolderContent::Free | FolderContent::Leftovers => return Err(no_team_yet()),
    };
    let fetched = sync::fetch_all(&link.team, &storage).await?;

    let app_db = state.app_db();
    let now = Timestamp::now().as_second();
    // Dropped without being committed if anything fails: the workspace is then not registered
    let tx = app_db.unchecked_transaction()?;
    let (entry, mut db) = workspaces::create(&tx, name, path, now)?;
    link.workspace_id.clone_from(&entry.id);
    let filled = sync::fill(&mut db, &link, &fetched)
        .and_then(|()| workspaces::set_github_login(&tx, &entry.id, Some(&login)))
        .and_then(|_| links::insert(&tx, &LocatedLink { link, location }))
        .and_then(|()| Ok(tx.commit()?));
    if let Err(error) = filled {
        drop(db);
        // Best effort: it's only what was just created
        let _ = fs::remove_file(&entry.path);
        return Err(error);
    }
    log::info!("Joined a team with the new workspace {:?}", entry.name);
    open_and_activate(state, &app_db, entry, db)
}

/// Follows the team of the active workspace to the copy of its folder at `location`, keeping the local changes.
///
/// Fails if it's the folder of another team. Returns the URL of the pull request that stays open in the former
/// repository, if any: the next push publishes its changes again, in the new one.
#[tauri::command]
pub async fn move_team(
    state: State<'_, AppState>,
    finder: State<'_, GhFinder>,
    github: State<'_, GitHub>,
    location: TeamLocation,
) -> Result<Option<String>> {
    move_to(&state, &*finder, &github, location).await
}

async fn move_to(
    state: &AppState,
    tokens: &impl TokenSource,
    github: &GitHub,
    location: TeamLocation,
) -> Result<Option<String>> {
    let (workspace, login) = connected_workspace(state)?;
    let current = links::get(&state.app_db(), &workspace.id)?;
    links::check_account(&current.link, Some(&login))?;
    if current.location == location {
        return Err(TodaiError::CommandError(
            "The team is already in this folder".into(),
        ));
    }
    let storage = open_storage(github, tokens, &login, &current.link, &location);
    storage.check().await?;
    let team = match links::look_into(&storage).await? {
        FolderContent::Team(team) => team,
        FolderContent::Free | FolderContent::Leftovers => return Err(no_team_yet()),
    };
    if team.id != current.link.team.id {
        return Err(TodaiError::CommandError(format!(
            "This folder is the one of another team, {:?}",
            team.name
        )));
    }
    let member = current.link.member.clone();
    relink(state, &current, location, member).await
}

/// Lets the team know the user by the GitHub account that the active workspace is now connected to.
///
/// Returns the URL of the pull request that stays open under their former account, if any: the next push publishes its
/// changes again.
#[tauri::command]
pub async fn confirm_team_account(
    state: State<'_, AppState>,
    finder: State<'_, GhFinder>,
    github: State<'_, GitHub>,
) -> Result<Option<String>> {
    confirm_account(&state, &*finder, &github).await
}

async fn confirm_account(
    state: &AppState,
    tokens: &impl TokenSource,
    github: &GitHub,
) -> Result<Option<String>> {
    let (workspace, login) = connected_workspace(state)?;
    let current = links::get(&state.app_db(), &workspace.id)?;
    if links::check_account(&current.link, Some(&login)).is_ok() {
        return Ok(None);
    }
    let member = member(state, tokens, github, &login).await?;
    // Which this account may not have access to
    let storage = open_storage(github, tokens, &login, &current.link, &current.location);
    storage.check().await?;
    let location = current.location.clone();
    relink(state, &current, location, member).await
}

/// Replaces the link `current` with a new one, for the same team. A pull request is the one of a link: the changes of
/// the open one, whose URL is returned, become changes to push again.
async fn relink(
    state: &AppState,
    current: &LocatedLink,
    location: TeamLocation,
    member: Member,
) -> Result<Option<String>> {
    let _synchronizing = state.synchronizing().await;
    let former = &current.link;
    let next = LocatedLink {
        link: TeamLink {
            id: Uuid::now_v7().to_string(),
            member,
            ..former.clone()
        },
        location,
    };
    let app_db = state.app_db();
    let (workspace, mut db) = still_active(state, &app_db, &former.workspace_id)?;
    links::check_account(&next.link, workspace.github_login.as_deref())?;
    if links::get(&app_db, &former.workspace_id)?.link.id != former.id {
        return Err(TodaiError::LinkNotInUse);
    }

    let mut records = Records::load(&db, &former.id)?;
    let left_open = records.start_over();
    let (former_login, login) = (&former.member.login, &next.link.member.login);
    if former_login != login {
        // As known here, those of this account were a teammate's: else, all of them would look like ones that the user
        // stopped sharing.
        let own_notes = format!("notes/{login}/");
        records
            .files
            .retain(|path, _| !path.starts_with(&own_notes));
    }
    let tx = db.transaction()?;
    // First: they're ignored if the link isn't replaced in the end
    records.save(&tx, &next.link.id)?;
    if former_login != login {
        let member = TeamFile::Member(next.link.member.clone());
        store::save(&tx, &member, login)?;
        let former_path = TeamPath::Member(former_login.clone()).to_string();
        if !records.files.contains_key(&former_path) {
            // The team never knew them
            store::remove_member(&tx, former_login)?;
        }
    }
    tx.commit()?;
    links::replace(&app_db, &next)?;
    Records::delete(&db, &former.id)?;
    log::info!("Replaced the team link {} with {}", former.id, next.link.id);
    Ok(left_open)
}

/// Makes the active workspace local again, keeping all its data. The team folder doesn't change.
///
/// Returns the URL of the pull request that stays open, if any.
#[tauri::command]
pub async fn leave_team(state: State<'_, AppState>) -> Result<Option<String>> {
    leave(&state).await
}

async fn leave(state: &AppState) -> Result<Option<String>> {
    let _synchronizing = state.synchronizing().await;
    let app_db = state.app_db();
    let Some(LocatedLink { link, .. }) = active_link(&app_db)? else {
        return Ok(None);
    };
    let db = state.db()?;
    let left_open = Records::load(&db, &link.id)?.open_url();
    links::remove(&app_db, &link.workspace_id)?;
    Records::delete(&db, &link.id)?;
    log::info!("Workspace {} left its team", link.workspace_id);
    Ok(left_open)
}

/// Where the synchronization of the active workspace stands, without asking GitHub: nothing if it's local.
#[tauri::command]
pub async fn get_sync_status(state: State<'_, AppState>) -> Result<Option<SyncStatus>> {
    status(&state)
}

fn status(state: &AppState) -> Result<Option<SyncStatus>> {
    let located = active_link(&state.app_db())?;
    located
        .map(|LocatedLink { link, .. }| sync::status(state, &link))
        .transpose()
}

/// Merges the team version into the active workspace, all at once or not at all. Backs it up first if this changes it.
#[tauri::command]
pub async fn pull_team(
    state: State<'_, AppState>,
    finder: State<'_, GhFinder>,
    github: State<'_, GitHub>,
) -> Result<PullOutcome> {
    pull(&state, &*finder, &github).await
}

async fn pull(state: &AppState, tokens: &impl TokenSource, github: &GitHub) -> Result<PullOutcome> {
    let (link, storage) = linked_storage(state, tokens, github)?;
    sync::pull(state, &link, &storage).await
}

/// What a push would publish, without asking GitHub: also what already waits in the open pull request.
#[tauri::command]
pub async fn preview_push(state: State<'_, AppState>) -> Result<Vec<PreviewedChange>> {
    sync::preview(&state, &current_link(&state)?)
}

/// Pulls, then publishes all the changes of the active workspace as a pull request, unless there's a conflict to resolve.
///
/// It's merged at once if `merge`, with what was already in review. Else, `reviewers` are asked to review it.
#[tauri::command]
pub async fn push_team(
    state: State<'_, AppState>,
    finder: State<'_, GhFinder>,
    github: State<'_, GitHub>,
    merge: bool,
    reviewers: Vec<String>,
) -> Result<PushOutcome> {
    push(&state, &*finder, &github, merge, reviewers).await
}

async fn push(
    state: &AppState,
    tokens: &impl TokenSource,
    github: &GitHub,
    merge: bool,
    reviewers: Vec<String>,
) -> Result<PushOutcome> {
    let (link, storage) = linked_storage(state, tokens, github)?;
    if merge {
        return sync::push(state, &link, &storage, PublishMode::Merge).await;
    }
    let reviewers = reviewers.into_iter().map(Login::try_from);
    let reviewers: Vec<Login> = reviewers.collect::<Result<_>>()?;
    sync::push_for_review(state, &link, &storage, &reviewers).await
}

/// The conflicts to resolve in the active workspace, by path.
#[tauri::command]
pub async fn list_team_conflicts(state: State<'_, AppState>) -> Result<Vec<DescribedConflict>> {
    sync::describe_conflicts(&state, &current_link(&state)?)
}

/// Resolves the conflict on the field `field` of the file at `path`, keeping the value of `side`.
#[tauri::command]
pub async fn resolve_team_conflict(
    state: State<'_, AppState>,
    path: String,
    field: String,
    side: Side,
) -> Result<()> {
    let link = current_link(&state)?;
    let _synchronizing = state.synchronizing().await;
    sync::resolve(&state, &link, &path, &field, side)
}

/// Gives up the changes of the pull request that was closed without being merged. Backs the workspace up first.
#[tauri::command]
pub async fn discard_team_changes(state: State<'_, AppState>) -> Result<()> {
    let link = current_link(&state)?;
    let _synchronizing = state.synchronizing().await;
    sync::discard_closed_proposal(&state, &link)
}

/// The link of the active workspace, which must have one.
fn current_link(state: &AppState) -> Result<TeamLink> {
    let located = active_link(&state.app_db())?;
    located
        .map(|located| located.link)
        .ok_or(TodaiError::LinkNotInUse)
}

/// The link of the active workspace, and its team folder as its GitHub account sees it: the one that the team knows.
fn linked_storage<'a, T: TokenSource>(
    state: &AppState,
    tokens: &'a T,
    github: &'a GitHub,
) -> Result<(TeamLink, GitHubStorage<'a, T>)> {
    let (workspace, login) = connected_workspace(state)?;
    let LocatedLink { link, location } = links::get(&state.app_db(), &workspace.id)?;
    links::check_account(&link, Some(&login))?;
    let storage = open_storage(github, tokens, &login, &link, &location);
    Ok((link, storage))
}

pub(super) fn active_link(app_db: &Connection) -> Result<Option<LocatedLink>> {
    match workspaces::active_id(app_db)? {
        Some(id) => links::find(app_db, &id),
        None => Ok(None),
    }
}

/// The active workspace, which must be connected to GitHub, with the login of its account.
fn connected_workspace(state: &AppState) -> Result<(DbWorkspace, String)> {
    let app_db = state.app_db();
    let id = workspaces::active_id(&app_db)?.ok_or(TodaiError::LinkNotInUse)?;
    let workspace = workspaces::get(&app_db, &id)?;
    let login = workspace.github_login.clone();
    Ok((workspace, login.ok_or(TodaiError::AccountNeeded)?))
}

/// The workspace `id` with its database, unless the user switched to another one meanwhile.
fn still_active<'a>(
    state: &'a AppState,
    app_db: &Connection,
    id: &str,
) -> Result<(DbWorkspace, DbGuard<'a>)> {
    if workspaces::active_id(app_db)?.as_deref() != Some(id) {
        return Err(TodaiError::LinkNotInUse);
    }
    Ok((workspaces::get(app_db, id)?, state.db()?))
}

fn ensure_local(app_db: &Connection, workspace: &DbWorkspace) -> Result<()> {
    match links::find(app_db, &workspace.id)? {
        None => Ok(()),
        Some(located) => Err(TodaiError::CommandError(format!(
            "The workspace {:?} is already shared with the team {:?}",
            workspace.name, located.link.team.name
        ))),
    }
}

fn no_team_yet() -> TodaiError {
    TodaiError::CommandError(
        "This folder contains no team yet: if someone just created it, their pull request must be merged first".into(),
    )
}

/// A team that doesn't exist yet.
fn new_team(name: &str) -> Result<TeamInfo> {
    let name = name.trim();
    if name.is_empty() {
        return Err(TodaiError::CommandError("Team name cannot be empty".into()));
    }
    let team = TeamInfo {
        format_version: FORMAT_VERSION,
        id: Uuid::now_v7().to_string().try_into()?,
        name: name.into(),
        created_at: Moment::from_second(Timestamp::now().as_second())?,
    };
    // As teammates will read it
    TeamFile::parse(&TeamPath::Team, &TeamFile::Team(team.clone()).to_text()?)?;
    Ok(team)
}

/// The user, as GitHub knows them.
async fn member(
    state: &AppState,
    tokens: &impl TokenSource,
    github: &GitHub,
    login: &str,
) -> Result<Member> {
    let user = github.user(tokens, login).await;
    state.note(Provider::GitHub, login, &user);
    let user = user.map_err(StorageProblem::from)?;
    Ok(Member {
        login: login.to_lowercase().try_into()?,
        github_id: user.id,
        name: user.name.filter(|name| !name.trim().is_empty()),
    })
}

/// The team folder at `location`, as `account` sees it: the one of `link`, as the GitHub CLI spells it.
fn open_storage<'a, T: TokenSource>(
    github: &'a GitHub,
    tokens: &'a T,
    account: &str,
    link: &TeamLink,
    location: &TeamLocation,
) -> GitHubStorage<'a, T> {
    let TeamLocation::GitHub(location) = location;
    GitHubStorage::new(github, tokens, account, location.clone(), &link.id)
}

#[cfg(test)]
#[path = "team_tests.rs"]
mod tests;
