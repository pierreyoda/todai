//! Pulling the team version into the workspace, pushing its changes, and resolving their conflicts.
//!
//! Local changes are what differs from the files as last synchronized (see `records`). The databases are never locked
//! while waiting for the storage: what it answered is then merged with the workspace as it is by then.
//!
//! A pull also keeps only one chantier, one sprint and one ticket for each Notion page (see `Working::merge_duplicates`).
//!
//! The notes that teammates share are only received, as are the members: each user only writes their own.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use jiff::{Timestamp, ZonedDateTime};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{
    files::{
        is_day, ItemId, LinkFile, Login, Member, Moment, NotesFile, PageId, SharedNote, TeamFile,
        TeamInfo, TeamPath, TicketFile,
    },
    links::{self, LocatedLink},
    merge::{
        is_same_content, is_same_value, merge, Conflict, Merge, DELETED_AT, NOTION_PAGE_ID, TEAMS,
        TEAM_PEOPLE, UPDATED_AT, UPDATED_BY,
    },
    records::{ConflictRecord, FileRecord, ProposalRecord, ProposalState, Records},
    storage::{
        Amendment, Change, Listing, Proposal, Publication, PublishMode, Published, Storage,
        StoredFile,
    },
    store,
    summary::{self, ItemSummary},
};
use crate::{
    backups::{self, BackupKind},
    database::models::DbWorkspace,
    errors::{Result, TodaiError},
    models::core::Day,
    state::{AppState, DbGuard},
    workspaces,
};

/// How many times a push starts again when the team version changes before it ends.
const PUSH_ATTEMPTS: usize = 3;

/// Where `team.json` is.
pub const TEAM_PATH: &str = "team.json";

/// The link between a workspace and a team folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamLink {
    /// Unique to this workspace on this computer.
    pub id: String,
    pub workspace_id: String,
    /// The user.
    pub member: Member,
    /// Published by the first push if the folder doesn't have it yet.
    pub team: TeamInfo,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PullOutcome {
    /// The items that changed in the workspace, its members aside.
    pub changed: usize,
    /// The conflicts to resolve, older ones included.
    pub conflicts: usize,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PushOutcome {
    NothingToPush,
    /// Nothing was published: the user must resolve them first.
    Conflicts {
        count: usize,
    },
    /// The changes are in the team version.
    Merged {
        files: usize,
    },
    /// The changes wait in the proposal at `url`.
    Proposed {
        files: usize,
        url: String,
        /// Why they weren't merged, or nobody was asked to review them, if that's what was asked.
        refusal: Option<String>,
    },
}

/// A change that a push would publish, or that's already in the open proposal.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct PreviewedChange {
    pub path: String,
    #[serde(flatten)]
    pub summary: ItemSummary,
    pub state: ChangeState,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ChangeState {
    /// Only in the workspace, at least partly.
    ToPush,
    InReview,
    /// In the open proposal, but not in the workspace anymore: a push removes it from there.
    Undone,
}

/// A conflict, as shown to the user.
#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DescribedConflict {
    pub path: String,
    /// E.g. "ticket".
    pub kind: &'static str,
    /// The title or name of the item.
    pub name: String,
    /// The field, with both values: those of a sprint or a chantier are its name, and those of a note its text.
    #[serde(flatten)]
    pub conflict: Conflict,
    /// Who last changed the item in the team version, if known.
    pub team_author: Option<String>,
}

/// A file of the team folder that's ignored, and never overwritten.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IncorrectFile {
    pub path: String,
    pub cause: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatus {
    /// The files that a push would change.
    pub to_push: usize,
    /// The files whose changes wait in the open proposal.
    pub in_review: usize,
    pub conflicts: usize,
    pub incorrect: Vec<IncorrectFile>,
    pub proposal: Option<ProposalRecord>,
    pub last_pulled_at: Option<Timestamp>,
}

/// Which value the user keeps for a field in conflict.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Local,
    Team,
}

/// Merges the team version into the workspace, all at once or not at all.
///
/// Backs the workspace up first if this changes it.
pub async fn pull(
    state: &AppState,
    link: &TeamLink,
    storage: &impl Storage,
) -> Result<PullOutcome> {
    let _synchronizing = state.synchronizing().await;
    let known = known_files(state, link)?;
    let fetched = fetch(&known, &link.team, storage, false).await?;
    apply(state, link, &fetched)
}

/// Reads all the files of `team`, for a workspace to create: see `fill`.
pub async fn fetch_all(team: &TeamInfo, storage: &impl Storage) -> Result<Fetched> {
    fetch(&BTreeMap::new(), team, storage, false).await
}

/// Pulls what `fetch_all` read into the new workspace whose database is `db`, not opened yet.
pub fn fill(db: &mut Connection, link: &TeamLink, fetched: &Fetched) -> Result<()> {
    let mut working = Working::load(db, link)?;
    working.merge(fetched)?;
    let tx = db.transaction()?;
    working.write(&tx, link)?;
    tx.commit()?;
    Ok(())
}

/// Publishes the new team of the link, with only the user in it: what they share waits for their first push.
pub async fn push_team(
    state: &AppState,
    link: &TeamLink,
    storage: &impl Storage,
    mode: PublishMode,
) -> Result<PushOutcome> {
    let is_included = |path: &str| path == TEAM_PATH || is_member(path);
    push_some(state, link, storage, (mode, &[]), is_included).await
}

/// Pulls, then publishes all the changes of the workspace as `mode` asks, unless there's a conflict to resolve.
pub async fn push(
    state: &AppState,
    link: &TeamLink,
    storage: &impl Storage,
    mode: PublishMode,
) -> Result<PushOutcome> {
    push_some(state, link, storage, (mode, &[]), |_| true).await
}

/// Pushes for `reviewers` to be asked to review the changes: also those already waiting in the open proposal.
pub async fn push_for_review(
    state: &AppState,
    link: &TeamLink,
    storage: &impl Storage,
    reviewers: &[Login],
) -> Result<PushOutcome> {
    let to = (PublishMode::Propose, reviewers);
    push_some(state, link, storage, to, |_| true).await
}

/// Pushes the files whose path `is_included`.
async fn push_some(
    state: &AppState,
    link: &TeamLink,
    storage: &impl Storage,
    (mode, reviewers): (PublishMode, &[Login]),
    is_included: fn(&str) -> bool,
) -> Result<PushOutcome> {
    let _synchronizing = state.synchronizing().await;
    for _ in 0..PUSH_ATTEMPTS {
        let known = known_files(state, link)?;
        let fetched = fetch(&known, &link.team, storage, true).await?;
        let pulled = apply(state, link, &fetched)?;
        if pulled.conflicts > 0 {
            return Ok(PushOutcome::Conflicts {
                count: pulled.conflicts,
            });
        }

        let (changes, summary, is_proposed) = {
            let session = Session::open(state, link)?;
            let working = Working::load(&session.db, link)?;
            let mut changes = working.changes()?;
            changes.retain(|change| is_included(&change.path));
            let is_proposed = working.records.is_open() && working.unproposed(&changes) == 0;
            let summary = working.summarize(&changes)?;
            (changes, summary, is_proposed)
        };
        let proposal_version = match &fetched.proposal {
            Proposal::Open { version, .. } => Some(version.clone()),
            _ => None,
        };
        // An open proposal can still be merged, or emptied if its changes were undone.
        let has_nothing_to_do = match mode {
            PublishMode::Propose => is_proposed && reviewers.is_empty(),
            PublishMode::Merge => false,
        } || (changes.is_empty() && proposal_version.is_none());
        if has_nothing_to_do {
            return Ok(PushOutcome::NothingToPush);
        }

        let publication = Publication {
            version: fetched.listing.version,
            proposal_version,
            changes,
            summary,
            mode,
            reviewers: reviewers.to_vec(),
        };
        let published = storage.publish(&publication).await?;
        if published == Published::Outdated {
            log::info!("The team folder changed during a push: pulling again");
            continue;
        }
        return record_published(state, link, publication.changes, published);
    }
    Err(TodaiError::TeamTooBusy)
}

/// Where the synchronization of the workspace stands, without asking the storage.
pub fn status(state: &AppState, link: &TeamLink) -> Result<SyncStatus> {
    let session = Session::open(state, link)?;
    let working = Working::load(&session.db, link)?;
    let changes = working.changes()?;
    let is_open = working.records.is_open();
    let files = &working.records.files;
    let incorrect = files.iter().filter_map(|(path, file)| {
        Some(IncorrectFile {
            path: path.clone(),
            cause: file.error.clone()?,
        })
    });
    Ok(SyncStatus {
        to_push: if is_open {
            working.unproposed(&changes)
        } else {
            changes.len()
        },
        in_review: files
            .values()
            .filter(|file| is_open && file.proposed.is_some() && file.proposed != file.base)
            .count(),
        conflicts: working.records.conflicts.len(),
        incorrect: incorrect.collect(),
        last_pulled_at: working
            .records
            .pulled_at
            .map(Timestamp::from_second)
            .transpose()?,
        proposal: working.records.proposal,
    })
}

/// What a push would publish, without asking the storage: all that isn't in the team version, by path.
pub fn preview(state: &AppState, link: &TeamLink) -> Result<Vec<PreviewedChange>> {
    let session = Session::open(state, link)?;
    let working = Working::load(&session.db, link)?;
    let is_open = working.records.is_open();
    let changes = working.changes()?;
    let mut preview = Vec::new();
    for (change, summary) in changes.iter().zip(working.summarize(&changes)?) {
        preview.push(PreviewedChange {
            path: change.path.clone(),
            summary,
            state: if is_open && working.is_proposed(change) {
                ChangeState::InReview
            } else {
                ChangeState::ToPush
            },
        });
    }
    if is_open {
        for path in working.undone(&changes) {
            let Some(proposed) = working.proposed(path) else {
                continue;
            };
            preview.push(PreviewedChange {
                path: path.into(),
                summary: summary::summarize(working.base(path).as_ref(), &proposed)?,
                state: ChangeState::Undone,
            });
        }
        preview.sort_by(|a, b| a.path.cmp(&b.path));
    }
    Ok(preview)
}

/// The conflicts to resolve, as `conflicts`, with what the user knows them by.
pub fn describe_conflicts(state: &AppState, link: &TeamLink) -> Result<Vec<DescribedConflict>> {
    let session = Session::open(state, link)?;
    let mut working = Working::load(&session.db, link)?;
    let conflicts = std::mem::take(&mut working.records.conflicts).into_iter();
    let described = conflicts.filter_map(|record| {
        let mut conflict = record.conflict;
        let (kind, name) = if is_day(&conflict.field) {
            // Rather than all those of the month
            ("note", conflict.field.clone())
        } else {
            summary::describe(working.items.get(&record.path)?)
        };
        for value in [&mut conflict.base, &mut conflict.local, &mut conflict.team] {
            if is_day(&conflict.field) {
                *value = value.get("content").cloned().unwrap_or_default();
            }
            if let Some(name) = working.name_of(&conflict.field, value) {
                *value = json!(name);
            }
        }
        Some(DescribedConflict {
            path: record.path,
            kind,
            name,
            conflict,
            team_author: record.team_author,
        })
    });
    Ok(described.collect())
}

/// The conflicts to resolve, with the current local values.
pub fn conflicts(state: &AppState, link: &TeamLink) -> Result<Vec<ConflictRecord>> {
    let session = Session::open(state, link)?;
    Ok(Working::load(&session.db, link)?.records.conflicts)
}

/// Resolves the conflict on the field `field` of the file at `path`, keeping the value of `side`.
pub fn resolve(
    state: &AppState,
    link: &TeamLink,
    path: &str,
    field: &str,
    side: Side,
) -> Result<()> {
    let mut session = Session::open(state, link)?;
    let mut working = Working::load(&session.db, link)?;
    let conflicts = &mut working.records.conflicts;
    let index = conflicts
        .iter()
        .position(|record| record.path == path && record.conflict.field == field)
        .ok_or_else(|| {
            TodaiError::CommandError(format!("No conflict on the {field} of {path} anymore"))
        })?;
    let record = conflicts.remove(index);
    let value = match side {
        Side::Local => record.conflict.local,
        Side::Team => record.conflict.team,
    };
    if let Some(item) = working.items.get(path) {
        // Whichever is kept, it's now a decision of the user's...
        let resolved = changed_now(item, &link.member, [(field, value)])?;
        // ... unless this leaves nothing of theirs.
        let base = working.base(path);
        let resolved = match base {
            Some(base) if is_same_content(&base, &resolved)? => base,
            _ => resolved,
        };
        working.set(path, resolved);
        // It can be the page of another chantier.
        working.merge_duplicates()?;
    }
    let tx = session.db.transaction()?;
    working.write(&tx, link)?;
    tx.commit()?;
    Ok(())
}

/// Whether the user's note of `day` is in the team version, or in their open proposal: teammates can have read it, and
/// it's in what the storage keeps of previous versions.
pub fn is_note_published(db: &Connection, link: &TeamLink, day: &Day) -> Result<bool> {
    let path = TeamPath::Notes(link.member.login.clone(), store::month(day)?).to_string();
    let records = Records::load(db, &link.id)?;
    let Some(file) = records.files.get(&path) else {
        return Ok(false);
    };
    let proposed = file.proposed.as_deref().filter(|_| records.is_open());
    let mut published = [file.base.as_deref(), proposed].into_iter();
    Ok(published.any(|content| {
        let file = read_known(&path, content);
        matches!(file, Some(TeamFile::Notes(file)) if file.notes.contains_key(day))
    }))
}

/// Gives up the changes of the user's proposal, closed without being accepted: its items get the content of the team
/// version, and those that aren't in it are deleted, but the dismissed chantiers. Backs the workspace up first.
pub fn discard_closed_proposal(state: &AppState, link: &TeamLink) -> Result<()> {
    let mut session = Session::open(state, link)?;
    let mut working = Working::load(&session.db, link)?;
    let is_closed = working
        .records
        .proposal
        .as_ref()
        .is_some_and(|proposal| proposal.state == ProposalState::Closed);
    if !is_closed {
        return Err(TodaiError::CommandError(
            "Only the changes of a closed proposal can be discarded".into(),
        ));
    }
    session.back_up(state, BackupKind::PreDiscard)?;

    let files = working.records.files.clone();
    for (path, _) in files.iter().filter(|(_, file)| file.proposed.is_some()) {
        // The team isn't an item: if it's still to be created, it stays so.
        let Some(item) = working.items.get(path) else {
            continue;
        };
        if working.dismissed.contains(path) {
            if let Some(file) = working.records.files.get_mut(path) {
                file.proposed = None;
            }
            continue;
        }
        let discarded = match (working.base(path), item) {
            (_, TeamFile::Member(_)) => continue,
            (base, TeamFile::Notes(local)) => TeamFile::Notes(still_shared(base, local)),
            (Some(base), _) => base,
            (None, TeamFile::Notion(_)) => {
                changed_now(item, &link.member, [("database", Value::Null)])?
            }
            (None, TeamFile::Recap(_)) => changed_now(item, &link.member, [("people", json!([]))])?,
            (None, item) => deleted_now(item, &link.member)?,
        };
        working.set(path, discarded);
        working
            .records
            .conflicts
            .retain(|record| record.path != *path);
        if let Some(file) = working.records.files.get_mut(path) {
            file.proposed = None;
        }
    }
    working.records.proposal = None;
    let tx = session.db.transaction()?;
    working.write(&tx, link)?;
    tx.commit()?;
    Ok(())
}

/// The notes that `local` shares, as in the team version: one that isn't in it becomes private, and one that the user
/// stopped sharing stays so.
fn still_shared(base: Option<TeamFile>, local: &NotesFile) -> NotesFile {
    let mut notes = NotesFile::empty(local.author.clone(), local.month.clone());
    if let Some(TeamFile::Notes(base)) = base {
        notes.notes = base.notes;
        notes.notes.retain(|day, _| local.notes.contains_key(day));
    }
    notes
}

/// `item` as deleted by `user`, now.
fn deleted_now(item: &TeamFile, user: &Member) -> Result<TeamFile> {
    let now = Moment::from_second(Timestamp::now().as_second())?;
    changed_now(item, user, [(DELETED_AT, json!(now))])
}

/// `item` with these fields changed by `user`, now.
fn changed_now<'a>(
    item: &TeamFile,
    user: &Member,
    changes: impl IntoIterator<Item = (&'a str, Value)>,
) -> Result<TeamFile> {
    let mut fields = item.fields()?;
    let now = Moment::from_second(Timestamp::now().as_second())?;
    // Notes have neither
    if fields.contains_key(UPDATED_AT) {
        fields.insert(UPDATED_AT.into(), json!(now));
        fields.insert(UPDATED_BY.into(), json!(user.login));
    }
    for (field, value) in changes {
        fields.insert(field.into(), value);
    }
    TeamFile::from_fields(&item.path(), fields)
}

/// The locked databases, checked to be still those of the link: the user can switch to another workspace, remove the
/// link, or connect another GitHub account, while the storage answers.
struct Session<'a> {
    // Locked first: see `AppState`.
    app_db: std::sync::MutexGuard<'a, Connection>,
    db: DbGuard<'a>,
    workspace: DbWorkspace,
}

impl<'a> Session<'a> {
    fn open(state: &'a AppState, link: &TeamLink) -> Result<Self> {
        let app_db = state.app_db();
        if workspaces::active_id(&app_db)?.as_ref() != Some(&link.workspace_id) {
            return Err(TodaiError::LinkNotInUse);
        }
        let current = links::find(&app_db, &link.workspace_id)?;
        let is_current = current.is_some_and(|LocatedLink { link: current, .. }| {
            (&current.id, &current.member) == (&link.id, &link.member)
        });
        if !is_current {
            return Err(TodaiError::LinkNotInUse);
        }
        let workspace = workspaces::get(&app_db, &link.workspace_id)?;
        links::check_account(link, workspace.github_login.as_deref())?;
        let db = state.db()?;
        Ok(Self {
            app_db,
            db,
            workspace,
        })
    }

    fn back_up(&self, state: &AppState, kind: BackupKind) -> Result<()> {
        let backup = backups::create(
            &self.app_db,
            state.backups_dir(),
            &self.workspace,
            &self.db,
            kind,
            &ZonedDateTime::now(),
        )?;
        log::info!(
            "Backed up workspace {:?} to {} before synchronizing it",
            self.workspace.name,
            backup.path
        );
        Ok(())
    }
}

/// What the storage answered.
pub struct Fetched {
    proposal: Proposal,
    listing: Listing,
    /// The files of the team version that aren't known yet.
    files: Vec<StoredFile>,
    /// What reviewers changed in the open proposal.
    amendments: Vec<Amendment>,
}

/// Whether the file at `path` is one to synchronize: with why its name is incorrect, if it looks like one but isn't.
fn file_path(path: &str) -> Option<Result<TeamPath>> {
    const FOLDERS: [&str; 6] = [
        "members/",
        "tags/",
        "sprints/",
        "chantiers/",
        "tickets/",
        "notes/",
    ];
    match path.parse() {
        Ok(path) => Some(Ok(path)),
        Err(error) => {
            let is_ours =
                path.ends_with(".json") && FOLDERS.iter().any(|folder| path.starts_with(folder));
            is_ours.then_some(Err(error))
        }
    }
}

fn known_files(state: &AppState, link: &TeamLink) -> Result<BTreeMap<String, FileRecord>> {
    let session = Session::open(state, link)?;
    Ok(Records::load(&session.db, &link.id)?.files)
}

async fn fetch(
    known: &BTreeMap<String, FileRecord>,
    team: &TeamInfo,
    storage: &impl Storage,
    with_amendments: bool,
) -> Result<Fetched> {
    // Before the files: if it's accepted, they have its changes.
    let proposal = storage.proposal().await?;
    let listing = storage.list().await?;
    let is_known = known.get(TEAM_PATH).is_some_and(|file| file.base.is_some());
    if is_known && !listing.revisions.contains_key(TEAM_PATH) {
        return Err(TodaiError::TeamFolderChanged(
            "it doesn't contain the team anymore".into(),
        ));
    }

    let unknown: Vec<String> = listing
        .revisions
        .iter()
        .filter(|(path, revision)| {
            matches!(file_path(path), Some(Ok(_)))
                // An incorrect one is always read again: a newer version of todai may accept it.
                && !known.get(*path).is_some_and(|file| {
                    file.error.is_none() && file.revision.as_ref() == Some(revision)
                })
        })
        .map(|(path, _)| path.clone())
        .collect();
    let files = if unknown.is_empty() {
        Vec::new()
    } else {
        storage.read(&listing.version, &unknown).await?
    };
    if let Some(file) = files.iter().find(|file| file.path == TEAM_PATH) {
        check_team(file, team)?;
    }

    let amendments = match &proposal {
        Proposal::Open { version, .. } if with_amendments => storage.amendments(version).await?,
        _ => Vec::new(),
    };
    Ok(Fetched {
        proposal,
        listing,
        files,
        amendments,
    })
}

/// Checks that `file`, the new `team.json`, can be read by this version of todai, and is of the team `linked`.
fn check_team(file: &StoredFile, linked: &TeamInfo) -> Result<()> {
    let content = file.content.as_deref().unwrap_or_default();
    match TeamFile::parse(&TeamPath::Team, content)? {
        TeamFile::Team(team) if team.id != linked.id => Err(TodaiError::TeamFolderChanged(
            "it's now the one of another team".into(),
        )),
        _ => Ok(()),
    }
}

fn apply(state: &AppState, link: &TeamLink, fetched: &Fetched) -> Result<PullOutcome> {
    let mut session = Session::open(state, link)?;
    let mut working = Working::load(&session.db, link)?;
    let has_items = working.items.values().any(|item| match item {
        TeamFile::Notes(notes) => working.is_ours(item) && !notes.notes.is_empty(),
        _ => working.is_ours(item),
    });

    working.merge(fetched)?;

    // Not while the workspace is empty, with nothing to lose yet
    let mut changed = working.changed.iter();
    if has_items && changed.any(|path| working.is_ours(&working.items[path])) {
        session.back_up(state, BackupKind::PrePull)?;
    }
    let tx = session.db.transaction()?;
    let changed = working.write(&tx, link)?;
    tx.commit()?;
    match working.base(TEAM_PATH) {
        Some(TeamFile::Team(team)) if team.name != link.team.name => {
            links::rename_team(&session.app_db, &link.id, &team.name)?;
        }
        _ => {}
    }
    if has_items && changed > 0 {
        // Only once the pull succeeded. A failure isn't one of the pull.
        let entry = &session.workspace;
        let keep = entry.auto_backup_keep;
        if let Err(error) = backups::prune(&session.app_db, &entry.id, BackupKind::PrePull, keep) {
            log::warn!("Cannot delete the older backups made before a pull: {error}");
        }
    }
    Ok(PullOutcome {
        changed,
        conflicts: working.records.conflicts.len(),
    })
}

fn record_published(
    state: &AppState,
    link: &TeamLink,
    changes: Vec<Change>,
    published: Published,
) -> Result<PushOutcome> {
    let mut session = Session::open(state, link)?;
    let mut records = Records::load(&session.db, &link.id)?;
    records.clear_proposal();
    let files = changes.len();
    let outcome = match published {
        Published::Merged { mut revisions } => {
            for Change { path, content, .. } in changes {
                let file = FileRecord {
                    // Read again by the next pull if the storage didn't tell
                    revision: Some(revisions.remove(&path).unwrap_or_default()),
                    base: Some(content),
                    ..FileRecord::default()
                };
                records.files.insert(path, file);
            }
            PushOutcome::Merged { files }
        }
        Published::Proposed { url, refusal } => {
            for Change { path, content, .. } in changes {
                records.files.entry(path).or_default().proposed = Some(content);
            }
            records.proposal = Some(ProposalRecord {
                state: ProposalState::Open,
                url: url.clone(),
                is_outdated: false,
            });
            PushOutcome::Proposed {
                files,
                url,
                refusal,
            }
        }
        Published::Outdated => return Err(TodaiError::TeamTooBusy),
    };
    let tx = session.db.transaction()?;
    records.save(&tx, &link.id)?;
    tx.commit()?;
    Ok(outcome)
}

/// The workspace being synchronized, in memory: `write` saves what changed.
struct Working<'a> {
    me: &'a Member,
    team: &'a TeamInfo,
    records: Records,
    /// As loaded, for the files that turn out to be incorrect when writing them.
    known: BTreeMap<String, FileRecord>,
    /// The items of the workspace, by path.
    items: BTreeMap<String, TeamFile>,
    /// The user's notes that they don't share, as loaded.
    private_notes: BTreeMap<Day, SharedNote>,
    /// The paths of the chantiers that the user dismissed, as loaded.
    dismissed: BTreeSet<String>,
    /// The paths of the items to write.
    changed: BTreeSet<String>,
    former_members: Vec<Login>,
}

impl<'a> Working<'a> {
    fn load(db: &Connection, link: &'a TeamLink) -> Result<Self> {
        let records = Records::load(db, &link.id)?;
        let items = store::load(db, &link.member.login)?;
        let mut working = Self {
            me: &link.member,
            team: &link.team,
            known: records.files.clone(),
            records,
            items: items
                .into_iter()
                .map(|item| (item.path().to_string(), item))
                .collect(),
            private_notes: store::private_notes(db)?,
            dismissed: store::dismissed_chantiers(db)?,
            changed: BTreeSet::new(),
            former_members: Vec::new(),
        };
        // The months where the user stopped sharing all their notes: that's a change too.
        for path in working.records.files.keys() {
            if let Ok(TeamPath::Notes(author, month)) = path.parse() {
                let none = || TeamFile::Notes(NotesFile::empty(author.clone(), month));
                if author == link.member.login {
                    working.items.entry(path.clone()).or_insert_with(none);
                }
            }
        }
        working.refresh_conflicts()?;
        Ok(working)
    }

    /// Updates the local values of the conflicts, and drops those that the user resolved by editing the item.
    fn refresh_conflicts(&mut self) -> Result<()> {
        for mut record in std::mem::take(&mut self.records.conflicts) {
            let Some(item) = self.items.get(&record.path) else {
                continue;
            };
            let conflict = &mut record.conflict;
            conflict.local = value(item, &conflict.field)?;
            if !is_settled(conflict) {
                self.records.conflicts.push(record);
            }
        }
        Ok(())
    }

    /// Whether `item` is the user's to change and push, rather than only received from its author.
    fn is_ours(&self, item: &TeamFile) -> bool {
        match item {
            TeamFile::Member(_) => false,
            TeamFile::Notes(notes) => notes.author == self.me.login,
            _ => true,
        }
    }

    /// The item to merge `team` with, if there's one.
    ///
    /// If `team` shares a note of the user for a day whose note is private here, it's from another computer: the
    /// private one is then part of the item, so as not to be replaced without asking. Unless it's private since the
    /// user stopped sharing it here, which some file of `known` then tells.
    fn local(&self, team: &TeamFile, known: [Option<&TeamFile>; 2]) -> Option<TeamFile> {
        let path = team.path().to_string();
        let local = self.items.get(&path);
        let TeamFile::Notes(team) = team else {
            return local.cloned();
        };
        let was_shared = |day: &Day| {
            let mut known = known.into_iter().flatten();
            known.any(|file| matches!(file, TeamFile::Notes(file) if file.notes.contains_key(day)))
        };
        let mut notes = match local {
            Some(TeamFile::Notes(local)) => local.clone(),
            _ => NotesFile::empty(team.author.clone(), team.month.clone()),
        };
        for day in team.notes.keys().filter(|day| !was_shared(day)) {
            if let Some(private) = self.private_notes.get(day) {
                notes.notes.entry(day.clone()).or_insert(private.clone());
            }
        }
        Some(TeamFile::Notes(notes))
    }

    fn set(&mut self, path: &str, item: TeamFile) {
        if self.items.get(path) != Some(&item) {
            self.items.insert(path.into(), item);
            self.changed.insert(path.into());
        }
    }

    /// The file at `path` as last synchronized.
    fn base(&self, path: &str) -> Option<TeamFile> {
        read_known(path, self.records.files.get(path)?.base.as_deref())
    }

    /// The file at `path` as proposed.
    fn proposed(&self, path: &str) -> Option<TeamFile> {
        read_known(path, self.records.files.get(path)?.proposed.as_deref())
    }

    /// Merges what the storage answered.
    fn merge(&mut self, fetched: &Fetched) -> Result<()> {
        self.note_proposal(&fetched.proposal);
        let is_accepted = fetched.proposal == Proposal::Accepted;
        for (path, revision) in &fetched.listing.revisions {
            if let Some(Err(error)) = file_path(path) {
                self.note_incorrect(path, revision, &error);
            }
        }
        for file in &fetched.files {
            self.receive(file, is_accepted)?;
        }
        self.forget_missing(&fetched.listing);
        if is_accepted {
            self.records.clear_proposal();
        }
        for amendment in &fetched.amendments {
            self.receive_amendment(amendment)?;
        }
        self.merge_duplicates()?;
        self.records.pulled_at = Some(Timestamp::now().as_second());
        Ok(())
    }

    /// Keeps one chantier, one sprint and one ticket for each Notion page.
    fn merge_duplicates(&mut self) -> Result<()> {
        self.merge_duplicate_groups(&CHANTIERS)?;
        self.merge_duplicate_groups(&SPRINTS)?;
        self.merge_duplicate_tickets()?;
        self.refresh_conflicts()
    }

    /// Keeps one chantier, or one sprint, for each Notion page, with the tickets and the text of the others, which are
    /// deleted: a member can link one to a page that another one imports. Also moves the tickets that a teammate added
    /// to one of the others before knowing.
    ///
    /// Every computer keeps the same one, and makes the same of it, so that this never leads to a conflict.
    fn merge_duplicate_groups(&mut self, kind: &GroupKind) -> Result<()> {
        let mut by_page: BTreeMap<String, Vec<Group>> = BTreeMap::new();
        for (path, item) in &self.items {
            if !path.starts_with(kind.folder) {
                continue;
            }
            let group = Group::read(path, item, kind)?;
            // Not while the user has to tell which page it's about
            if let Some(page) = &group.page {
                if !self.is_asked(path, NOTION_PAGE_ID) {
                    by_page.entry(page.clone()).or_default().push(group);
                }
            }
        }

        let mut replaced: HashMap<String, String> = HashMap::new();
        for mut groups in by_page.into_values() {
            groups.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
            let is_asked = |group: &Group| self.is_asked(&group.path, DELETED_AT);
            // One that the team deleted, and that changed here, can be another one's duplicate, but isn't sure to stay.
            let kept = groups
                .iter()
                .position(|group| !group.is_deleted && !is_asked(group));
            let Some(kept) = kept else {
                continue;
            };
            let mut kept = groups.remove(kept);
            // Whether the deletion made here is confirmed is asked too.
            groups.retain(|other| !other.is_deleted || !is_asked(other));
            let before = kept.clone();
            for other in groups {
                if !other.is_deleted {
                    kept.text = joined(kept.text, other.text.as_deref());
                    if other.syncs_tickets && !kept.syncs_tickets {
                        kept.teams = other.teams;
                    }
                    kept.syncs_tickets |= other.syncs_tickets;
                    kept.is_from_sprint &= other.is_from_sprint;
                    let deleted = deleted_now(&self.items[&other.path], self.me)?;
                    self.set(&other.path, deleted);
                    let conflicts = &mut self.records.conflicts;
                    conflicts.retain(|record| record.path != other.path);
                }
                replaced.insert(other.id, kept.id.clone());
            }
            if kept != before {
                let mut changes = vec![
                    (kind.text, json!(kept.text)),
                    (SYNC_TICKETS, json!(kept.syncs_tickets)),
                ];
                if kind.can_be_from_sprint {
                    changes.push((FROM_SPRINT, json!(kept.is_from_sprint)));
                }
                if kind.has_teams {
                    changes.extend(kept.teams);
                }
                self.set(
                    &kept.path,
                    changed_now(&self.items[&kept.path], self.me, changes)?,
                );
            }
        }
        if replaced.is_empty() {
            return Ok(());
        }

        let mut moved = Vec::new();
        for (path, item) in &self.items {
            if let TeamFile::Ticket(ticket) = item {
                let id = (kind.of_ticket)(ticket).as_ref().map(ItemId::as_str);
                if let Some(kept) = id.and_then(|id| replaced.get(id)) {
                    let changes = [(kind.ticket_field, json!(kept))];
                    moved.push((path.clone(), changed_now(item, self.me, changes)?));
                }
            }
        }
        for (path, ticket) in moved {
            self.set(&path, ticket);
        }
        Ok(())
    }

    /// Keeps one synced ticket for each Notion page, the oldest, with what the user and their teammates made of the
    /// others, which are deleted: a member can sync a ticket that they had, while another one gets a new one.
    ///
    /// As for the chantiers, every computer makes the same of them.
    fn merge_duplicate_tickets(&mut self) -> Result<()> {
        let mut by_page: BTreeMap<PageId, Vec<TicketFile>> = BTreeMap::new();
        for (path, item) in &self.items {
            if let TeamFile::Ticket(ticket) = item {
                if let Some(page) = &ticket.notion_page_id {
                    // Deleted ones have nothing to give.
                    if ticket.deleted_at.is_none()
                        && !self.is_asked(path, NOTION_PAGE_ID)
                        && !self.is_asked(path, DELETED_AT)
                    {
                        by_page
                            .entry(page.clone())
                            .or_default()
                            .push(ticket.clone());
                    }
                }
            }
        }
        for mut tickets in by_page.into_values().filter(|tickets| tickets.len() > 1) {
            tickets.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
            let mut kept = tickets.remove(0);
            for other in tickets {
                let file = TeamFile::Ticket(other.clone());
                let path = file.path().to_string();
                // Without its links: each is in one ticket only.
                let without_links = changed_now(&file, self.me, [("links", json!([]))])?;
                self.set(&path, deleted_now(&without_links, self.me)?);
                self.records.conflicts.retain(|record| record.path != path);
                merge_into(&mut kept, other);
            }
            let changes = [
                ("description", json!(kept.description)),
                ("day", json!(kept.day)),
                ("sprintId", json!(kept.sprint_id)),
                ("assignee", json!(kept.assignee)),
                ("estimate", json!(kept.estimate)),
                ("urgent", json!(kept.urgent)),
                ("tagIds", json!(kept.tag_ids)),
                ("links", json!(kept.links)),
            ];
            let path = TeamFile::Ticket(kept).path().to_string();
            let changed = changed_now(&self.items[&path], self.me, changes)?;
            if !is_same_content(&self.items[&path], &changed)? {
                self.set(&path, changed);
            }
        }
        Ok(())
    }

    /// Whether the user has to pick a value for `field` of the file at `path`.
    fn is_asked(&self, path: &str, field: &str) -> bool {
        let mut conflicts = self.records.conflicts.iter();
        conflicts.any(|record| record.path == path && record.conflict.field == field)
    }

    fn note_proposal(&mut self, proposal: &Proposal) {
        let previous = self.records.proposal.take();
        self.records.proposal = match proposal {
            Proposal::Open { url, .. } => Some(ProposalRecord {
                state: ProposalState::Open,
                url: url.clone(),
                is_outdated: previous.is_some_and(|previous| {
                    previous.state == ProposalState::Open && previous.is_outdated
                }),
            }),
            Proposal::Accepted => None,
            // Kept to push its changes again, or to discard them
            Proposal::Rejected { url } if self.records.has_proposed_files() => {
                Some(ProposalRecord {
                    state: ProposalState::Closed,
                    url: url.clone(),
                    is_outdated: false,
                })
            }
            Proposal::None if self.records.has_proposed_files() => {
                previous.map(|previous| ProposalRecord {
                    state: ProposalState::Closed,
                    ..previous
                })
            }
            Proposal::Rejected { .. } | Proposal::None => None,
        };
    }

    /// Ignores the file at `path`, keeping its last correct content to merge with once it's fixed.
    fn note_incorrect(&mut self, path: &str, revision: &str, error: &TodaiError) {
        let cause = match error {
            TodaiError::InvalidTeamFile { cause, .. } => cause.clone(),
            error => error.to_string(),
        };
        log::warn!("Ignoring {path}, which is incorrect: {cause}");
        let file = self.records.files.entry(path.into()).or_default();
        file.revision = Some(revision.into());
        file.error = Some(cause);
    }

    /// Reads a file of the storage, checking that it's not the same ticket as in another month.
    fn read(&self, at: &str, content: Option<&str>) -> Result<TeamFile> {
        let path: TeamPath = at.parse()?;
        let content = content.ok_or_else(|| TodaiError::InvalidTeamData("it isn't text".into()))?;
        let read = TeamFile::parse(&path, content)?;
        if let TeamPath::Ticket(_, id) = &path {
            let suffix = format!("/{id}.json");
            let same_id = self.items.keys().find(|other| {
                other.starts_with("tickets/") && other.ends_with(&suffix) && *other != at
            });
            if let Some(other) = same_id {
                return Err(TodaiError::InvalidTeamData(format!("{other} has its ID")));
            }
        }
        Ok(read)
    }

    /// Merges a new file of the team version. If the user's proposal `is_accepted`, it comes from what they proposed.
    fn receive(&mut self, file: &StoredFile, is_accepted: bool) -> Result<()> {
        let path = file.path.as_str();
        let team = match self.read(path, file.content.as_deref()) {
            Ok(team) => team,
            Err(error) => {
                self.note_incorrect(path, &file.revision, &error);
                return Ok(());
            }
        };
        let base = self.base(path);
        let proposed = self.proposed(path);
        match (&team, self.local(&team, [base.as_ref(), proposed.as_ref()])) {
            (TeamFile::Team(_), _) => {}
            // Each member only writes their own file.
            (TeamFile::Member(member), _) if member.login == self.me.login => {}
            (_, None) => self.set(path, team.clone()),
            _ if !self.is_ours(&team) => self.set(path, team.clone()),
            (_, Some(local)) => {
                let merged = if is_accepted {
                    merge(proposed.as_ref().or(base.as_ref()), None, &local, &team)?
                } else {
                    merge(base.as_ref(), proposed.as_ref(), &local, &team)?
                };
                let author = value(&team, UPDATED_BY)?.as_str().map(String::from);
                self.settle(path, merged, base.as_ref(), &team, author)?;
            }
        }

        if let (Some(proposed), Some(proposal)) = (&proposed, &mut self.records.proposal) {
            let is_new = match &base {
                Some(base) => !is_same_content(base, &team)?,
                None => true,
            };
            proposal.is_outdated |= is_new && !is_same_content(proposed, &team)?;
        }
        let record = self.records.files.entry(path.into()).or_default();
        record.base = file.content.clone();
        record.revision = Some(file.revision.clone());
        record.error = None;
        Ok(())
    }

    /// Merges what a reviewer made of a file of the user's open proposal.
    fn receive_amendment(&mut self, amendment: &Amendment) -> Result<()> {
        let path = amendment.path.as_str();
        let content = amendment.content.as_deref();
        match file_path(path) {
            Some(Ok(_)) => {}
            // Not one of todai's files
            _ => return Ok(()),
        }
        // Not ignored: pushing would replace it.
        let amended = self.read(path, content).map_err(|error| match error {
            error @ TodaiError::InvalidTeamFile { .. } => error,
            error => TodaiError::InvalidTeamFile {
                path: path.into(),
                cause: error.to_string(),
            },
        })?;
        let before = read_known(path, amendment.before.as_deref());
        match (&amended, self.local(&amended, [before.as_ref(), None])) {
            (TeamFile::Member(member), _) if member.login != self.me.login => return Ok(()),
            (TeamFile::Team(_) | TeamFile::Member(_), _) => {}
            _ if !self.is_ours(&amended) => return Ok(()),
            (_, None) => self.set(path, amended.clone()),
            (_, Some(local)) => {
                let merged = merge(before.as_ref(), None, &local, &amended)?;
                self.settle(path, merged, before.as_ref(), &amended, None)?;
            }
        }
        self.records.files.entry(path.into()).or_default().proposed = amendment.content.clone();
        Ok(())
    }

    /// Takes the result of a merge with `team`, which was `team_before` until now, and its conflicts. Those that were
    /// already there stay until they're resolved: the merge doesn't find them again, as its base has the team's value.
    fn settle(
        &mut self,
        path: &str,
        merged: Merge,
        team_before: Option<&TeamFile>,
        team: &TeamFile,
        author: Option<String>,
    ) -> Result<()> {
        let mut conflicts = merged.conflicts;
        let mut records = Vec::new();
        for old in std::mem::take(&mut self.records.conflicts) {
            if old.path != path {
                records.push(old);
                continue;
            }
            let field = &old.conflict.field;
            if let Some(index) = conflicts.iter().position(|new| new.field == *field) {
                // Unless the team went back to what it was: only the user's change is left.
                if is_same_value(field, &conflicts[index].team, &old.conflict.base) {
                    conflicts.remove(index);
                } else {
                    conflicts[index].base = old.conflict.base;
                }
                continue;
            }
            let team_value = value(team, field)?;
            let is_unchanged = match team_before {
                Some(before) => is_same_value(field, &value(before, field)?, &team_value),
                None => false,
            };
            // As above
            if !is_unchanged && is_same_value(field, &team_value, &old.conflict.base) {
                continue;
            }
            let conflict = Conflict {
                local: value(&merged.file, field)?,
                team: if is_unchanged {
                    old.conflict.team
                } else {
                    team_value
                },
                ..old.conflict
            };
            if !is_settled(&conflict) {
                records.push(ConflictRecord { conflict, ..old });
            }
        }
        records.extend(conflicts.into_iter().map(|conflict| ConflictRecord {
            path: path.into(),
            conflict,
            team_author: author.clone(),
        }));

        // If it may be deleted, that's the only question; if it is, there's none.
        let is_about_deletion =
            |record: &ConflictRecord| record.path == path && record.conflict.field == DELETED_AT;
        if records.iter().any(is_about_deletion) || !value(&merged.file, DELETED_AT)?.is_null() {
            records.retain(|record| record.path != path || is_about_deletion(record));
        }
        records.sort_by(|a, b| (&a.path, &a.conflict.field).cmp(&(&b.path, &b.conflict.field)));
        self.records.conflicts = records;
        self.set(path, merged.file);
        Ok(())
    }

    /// Forgets the files that aren't in the team version anymore: members who left. todai never removes the others, so
    /// someone did by hand: they're kept here, as new ones to push, but the notes of teammates.
    fn forget_missing(&mut self, listing: &Listing) {
        let mut former_notes = Vec::new();
        for (path, file) in &mut self.records.files {
            if file.revision.is_none() || listing.revisions.contains_key(path) {
                continue;
            }
            *file = FileRecord {
                proposed: file.proposed.take(),
                ..FileRecord::default()
            };
            self.records.conflicts.retain(|record| record.path != *path);
            match path.parse() {
                Ok(TeamPath::Member(login)) if login != self.me.login => {
                    self.items.remove(path);
                    self.former_members.push(login);
                }
                Ok(TeamPath::Notes(author, month)) if author != self.me.login => {
                    former_notes.push((path.clone(), NotesFile::empty(author, month)));
                }
                _ => {}
            }
        }
        for (path, none) in former_notes {
            self.set(&path, TeamFile::Notes(none));
        }
    }

    /// Everything that differs from the team version, but what's incorrect there: it's never overwritten. Nothing of the
    /// dismissed chantiers either: a pull still updates them, for them to be as the team has them once brought back.
    fn changes(&self) -> Result<Vec<Change>> {
        let me = TeamFile::Member(self.me.clone());
        // Not among the items, and only written to create it
        let team = match self.base(TEAM_PATH) {
            Some(_) => None,
            None => Some(TeamFile::Team(self.team.clone())),
        };
        let items = self.items.values().filter(|item| self.is_ours(item));
        let mut changes = Vec::new();
        for item in items.chain([&me]).chain(&team) {
            let path = item.path().to_string();
            let record = self.records.files.get(&path);
            if record.is_some_and(|record| record.error.is_some()) || self.dismissed.contains(&path)
            {
                continue;
            }
            let content = match self.base(&path) {
                Some(base) if is_same_content(&base, item)? => continue,
                // With what never changes as the team has it
                Some(base) => merge(Some(&base), None, item, &base)?.file,
                // Never shared: nobody has a copy to delete.
                None if !value(item, DELETED_AT)?.is_null() => continue,
                None if matches!(item, TeamFile::Notes(notes) if notes.notes.is_empty()) => {
                    continue
                }
                None if matches!(item, TeamFile::Notion(notion) if notion.database.is_none()) => {
                    continue
                }
                None if matches!(item, TeamFile::Recap(recap) if recap.people.is_empty()) => {
                    continue
                }
                None => item.clone(),
            };
            // As already proposed, rather than with another update date
            let content = match self.proposed(&path) {
                Some(proposed) if is_same_content(&proposed, &content)? => proposed,
                _ => content,
            };
            changes.push(Change {
                content: content.to_text()?,
                revision: record.and_then(|record| record.revision.clone()),
                path,
            });
        }
        changes.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(changes)
    }

    /// What `changes` make of the team version.
    fn summarize(&self, changes: &[Change]) -> Result<Vec<ItemSummary>> {
        let summaries = changes.iter().map(|change| {
            let after = TeamFile::parse(&change.path.parse()?, &change.content)?;
            summary::summarize(self.base(&change.path).as_ref(), &after)
        });
        summaries.collect()
    }

    /// The name of the item that `value` refers to, if `field` is the ID of one.
    fn name_of(&self, field: &str, value: &Value) -> Option<String> {
        let (folder, unknown) = match field {
            "sprintId" => ("sprints", "Unknown sprint"),
            "chantierId" => ("chantiers", "Unknown chantier"),
            _ => return None,
        };
        let id = value.as_str()?;
        let item = self.items.get(&format!("{folder}/{id}.json"));
        Some(item.map_or_else(|| unknown.into(), |item| summary::describe(item).1))
    }

    /// Whether the proposal has `change` as it is.
    fn is_proposed(&self, change: &Change) -> bool {
        let file = self.records.files.get(&change.path);
        file.is_some_and(|file| file.proposed.as_ref() == Some(&change.content))
    }

    /// The files that the proposal wouldn't have anymore, with only `changes`.
    fn undone(&self, changes: &[Change]) -> Vec<&str> {
        let kept: BTreeSet<&str> = changes.iter().map(|change| change.path.as_str()).collect();
        let files = self.records.files.iter();
        // What's proposed and already in the team version needs nothing more.
        files
            .filter(|(path, file)| {
                file.proposed.is_some()
                    && file.proposed != file.base
                    && !kept.contains(path.as_str())
            })
            .map(|(path, _)| path.as_str())
            .collect()
    }

    /// How many files `changes` would change in the proposal, those it wouldn't have anymore included.
    fn unproposed(&self, changes: &[Change]) -> usize {
        let different = changes.iter().filter(|change| !self.is_proposed(change));
        different.count() + self.undone(changes).len()
    }

    /// Writes the records and the items that changed, returning how many (members aside). To call within a transaction.
    fn write(&mut self, tx: &rusqlite::Transaction, link: &TeamLink) -> Result<usize> {
        let mut written = 0;
        let mut changed: Vec<String> = std::mem::take(&mut self.changed).into_iter().collect();
        // The deleted tickets first: a link of one can be in the ticket that replaces it.
        changed.sort_by_key(|path| {
            !matches!(&self.items[path], TeamFile::Ticket(ticket) if ticket.deleted_at.is_some())
        });
        for path in changed {
            tx.execute_batch("SAVEPOINT item")?;
            match store::save(tx, &self.items[&path], &self.me.login) {
                Ok(()) => written += usize::from(!is_member(&path)),
                // Only seen when writing it, e.g. a link that another ticket has: as any other incorrect file
                Err(error @ TodaiError::InvalidTeamFile { .. }) => {
                    tx.execute_batch("ROLLBACK TO item")?;
                    let received = self.records.files.remove(&path).unwrap_or_default();
                    if let Some(known) = self.known.get(&path) {
                        self.records.files.insert(path.clone(), known.clone());
                    }
                    self.records.conflicts.retain(|record| record.path != path);
                    self.note_incorrect(&path, &received.revision.unwrap_or_default(), &error);
                }
                Err(error) => return Err(error),
            }
            tx.execute_batch("RELEASE item")?;
        }
        for login in &self.former_members {
            store::remove_member(tx, login)?;
        }
        store::save(tx, &TeamFile::Member(self.me.clone()), &self.me.login)?;
        self.records.save(tx, &link.id)?;
        Ok(written)
    }
}

/// Whether `path` is the one of a member's file, rather than of an item.
fn is_member(path: &str) -> bool {
    path.starts_with("members/")
}

/// The field telling whether a chantier or a sprint has the tickets of its page.
const SYNC_TICKETS: &str = "syncTickets";
/// The one telling whether a chantier is only there for the tickets of a sprint.
const FROM_SPRINT: &str = "fromSprint";

/// What tickets are planned in, and how its files say so.
struct GroupKind {
    folder: &'static str,
    /// The field with what the user writes about it.
    text: &'static str,
    can_be_from_sprint: bool,
    has_teams: bool,
    ticket_field: &'static str,
    of_ticket: fn(&TicketFile) -> &Option<ItemId>,
}

const CHANTIERS: GroupKind = GroupKind {
    folder: "chantiers/",
    text: "description",
    can_be_from_sprint: true,
    has_teams: false,
    ticket_field: "chantierId",
    of_ticket: |ticket| &ticket.chantier_id,
};

const SPRINTS: GroupKind = GroupKind {
    folder: "sprints/",
    text: "goal",
    can_be_from_sprint: false,
    has_teams: true,
    ticket_field: "sprintId",
    of_ticket: |ticket| &ticket.sprint_id,
};

/// A chantier or a sprint, as far as merging it with another one of the same page goes.
#[derive(Clone, PartialEq)]
struct Group {
    path: String,
    id: String,
    page: Option<String>,
    text: Option<String>,
    syncs_tickets: bool,
    is_from_sprint: bool,
    /// Whose tickets it has: the fields about it.
    teams: [(&'static str, Value); 2],
    created_at: Moment,
    is_deleted: bool,
}

impl Group {
    fn read(path: &str, item: &TeamFile, kind: &GroupKind) -> Result<Self> {
        let mut fields = item.fields()?;
        let mut take = |field: &str| fields.remove(field).unwrap_or_default();
        Ok(Self {
            path: path.into(),
            id: serde_json::from_value(take("id"))?,
            page: serde_json::from_value(take(NOTION_PAGE_ID))?,
            text: serde_json::from_value(take(kind.text))?,
            syncs_tickets: take(SYNC_TICKETS) == json!(true),
            is_from_sprint: take(FROM_SPRINT) == json!(true),
            teams: [
                (TEAMS, take(TEAMS)),
                (
                    TEAM_PEOPLE,
                    match take(TEAM_PEOPLE) {
                        Value::Null => json!([]),
                        people => people,
                    },
                ),
            ],
            created_at: serde_json::from_value(take("createdAt"))?,
            is_deleted: !take(DELETED_AT).is_null(),
        })
    }
}

/// The text of a chantier or of a ticket followed by that of its duplicate, unless they already have them.
fn joined(notes: Option<String>, others: Option<&str>) -> Option<String> {
    match (notes, others) {
        (Some(notes), Some(others)) if !notes.contains(others) => {
            Some(format!("{notes}\n\n{others}"))
        }
        (None, Some(others)) => Some(others.into()),
        (notes, _) => notes,
    }
}

/// Gives `kept` what it misses from `other`, a ticket of the same Notion page.
fn merge_into(kept: &mut TicketFile, other: TicketFile) {
    kept.description = joined(kept.description.take(), other.description.as_deref());
    kept.day = kept.day.take().or(other.day);
    kept.sprint_id = kept.sprint_id.take().or(other.sprint_id);
    kept.assignee = kept.assignee.take().or(other.assignee);
    kept.estimate = kept.estimate.or(other.estimate);
    kept.urgent |= other.urgent;
    for tag_id in other.tag_ids {
        if !kept.tag_ids.contains(&tag_id) {
            kept.tag_ids.push(tag_id);
        }
    }
    let target = |link: &LinkFile| {
        let parsed = crate::links::parse(link.url.as_str());
        let notion = parsed.ok().and_then(|link| link.notion);
        notion.map_or_else(|| link.url.as_str().to_string(), |notion| notion.id)
    };
    for link in other.links {
        if kept
            .links
            .iter()
            .all(|known| target(known) != target(&link))
        {
            kept.links.push(link);
        }
    }
}

/// The value of `field` in `file`, `null` if it doesn't have it.
fn value(file: &TeamFile, field: &str) -> Result<Value> {
    Ok(file.fields()?.remove(field).unwrap_or_default())
}

/// Whether there's nothing left to pick between both sides.
fn is_settled(conflict: &Conflict) -> bool {
    match conflict.field.as_str() {
        // Deleted on both sides, whenever that was
        DELETED_AT => conflict.local.is_null() == conflict.team.is_null(),
        // Not shared anymore on either
        field if is_day(field) && (conflict.local.is_null() || conflict.team.is_null()) => true,
        field => is_same_value(field, &conflict.local, &conflict.team),
    }
}

/// A file as recorded: always correct when it was.
fn read_known(path: &str, content: Option<&str>) -> Option<TeamFile> {
    TeamFile::parse(&path.parse().ok()?, content?).ok()
}

#[cfg(test)]
#[path = "sync_tests.rs"]
mod tests;
