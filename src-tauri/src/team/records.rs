//! What the workspace database keeps about its synchronization: the files as last synchronized, the user's proposal,
//! and the conflicts. Always of one link: the records of another one, e.g. from a backup, are ignored.

use std::collections::BTreeMap;

use rusqlite::{named_params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::Value;

use super::merge::Conflict;
use crate::{database::models::DbTimestamp, errors::Result};

/// A file of the team folder: a row of `sync_files`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileRecord {
    /// Its last correct content in the team version.
    pub base: Option<String>,
    /// Of its content in the team version, correct or not. `None` while it's not in it.
    pub revision: Option<String>,
    /// What the user's proposal makes of it, if it changes it.
    pub proposed: Option<String>,
    /// Why its content in the team version is ignored, if it's incorrect.
    pub error: Option<String>,
}

/// A field that both the user and the team changed.
#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConflictRecord {
    pub path: String,
    #[serde(flatten)]
    pub conflict: Conflict,
    /// Who made the team's change, if known: a GitHub username, in lowercase.
    pub team_author: Option<String>,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProposalState {
    Open,
    /// Without being accepted.
    Closed,
}

impl ProposalState {
    const DB_OPEN: &str = "open";
    const DB_CLOSED: &str = "closed";

    /// The `proposal_state` column.
    fn to_db(self) -> &'static str {
        match self {
            Self::Open => Self::DB_OPEN,
            Self::Closed => Self::DB_CLOSED,
        }
    }
}

/// The user's proposal, until it's accepted.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProposalRecord {
    pub state: ProposalState,
    pub url: String,
    /// Whether the team changed one of its files since: pushing again updates it.
    pub is_outdated: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Records {
    /// By path.
    pub files: BTreeMap<String, FileRecord>,
    pub conflicts: Vec<ConflictRecord>,
    pub proposal: Option<ProposalRecord>,
    pub pulled_at: Option<DbTimestamp>,
}

impl Records {
    pub fn load(db: &Connection, link_id: &str) -> Result<Self> {
        let files = db
            .prepare_cached("SELECT * FROM sync_files WHERE link_id = ?1")?
            .query_map([link_id], |row| {
                Ok((
                    row.get("path")?,
                    FileRecord {
                        base: row.get("base_content")?,
                        revision: row.get("base_revision")?,
                        proposed: row.get("proposed_content")?,
                        error: row.get("error")?,
                    },
                ))
            })?
            .collect::<rusqlite::Result<_>>()?;

        let mut statement = db.prepare_cached(
            "SELECT * FROM sync_conflicts WHERE link_id = ?1 ORDER BY path, field",
        )?;
        let mut rows = statement.query([link_id])?;
        let mut conflicts = Vec::new();
        while let Some(row) = rows.next()? {
            let value = |column: &str| -> Result<Value> {
                Ok(serde_json::from_str(&row.get::<_, String>(column)?)?)
            };
            conflicts.push(ConflictRecord {
                path: row.get("path")?,
                conflict: Conflict {
                    field: row.get("field")?,
                    base: value("base_value")?,
                    local: value("local_value")?,
                    team: value("team_value")?,
                },
                team_author: row.get("team_author")?,
            });
        }

        let state = db
            .prepare_cached("SELECT * FROM sync_state WHERE link_id = ?1")?
            .query_row([link_id], |row| {
                let state: Option<String> = row.get("proposal_state")?;
                let url: Option<String> = row.get("proposal_url")?;
                let is_outdated = row.get("proposal_outdated")?;
                // The database only accepts them both set, or both `NULL`.
                let proposal = state.zip(url).map(|(state, url)| ProposalRecord {
                    state: match state.as_str() {
                        ProposalState::DB_OPEN => ProposalState::Open,
                        _ => ProposalState::Closed,
                    },
                    url,
                    is_outdated,
                });
                Ok((proposal, row.get("pulled_at")?))
            })
            .optional()?;
        let (proposal, pulled_at) = state.unwrap_or_default();
        Ok(Self {
            files,
            conflicts,
            proposal,
            pulled_at,
        })
    }

    /// Keeps only what's true of the team wherever its folder is, and whoever publishes to it: all the files are to be
    /// read again. Returns the URL of the open proposal, if any: its changes are to be pushed again.
    pub fn start_over(&mut self) -> Option<String> {
        self.files.retain(|_, file| file.base.is_some());
        for file in self.files.values_mut() {
            *file = FileRecord {
                base: file.base.take(),
                // None of the new folder is known yet
                revision: Some(String::new()),
                ..FileRecord::default()
            };
        }
        self.pulled_at = None;
        let open = self.open_url();
        self.proposal = None;
        open
    }

    /// The URL of the proposal, while it's open.
    pub fn open_url(&self) -> Option<String> {
        let proposal = self.proposal.as_ref()?;
        (proposal.state == ProposalState::Open).then(|| proposal.url.clone())
    }

    /// Forgets the records of the link `link_id`. To call within a transaction.
    pub fn delete(db: &Connection, link_id: &str) -> Result<()> {
        for table in ["sync_files", "sync_conflicts", "sync_state"] {
            db.execute(
                &format!("DELETE FROM {table} WHERE link_id = ?1"),
                [link_id],
            )?;
        }
        Ok(())
    }

    /// Replaces the records of the link `link_id`. To call within a transaction.
    pub fn save(&self, db: &Connection, link_id: &str) -> Result<()> {
        Self::delete(db, link_id)?;
        let mut insert_file = db.prepare_cached(
            "INSERT INTO sync_files (link_id, path, base_content, base_revision, proposed_content, error)
             VALUES (:link_id, :path, :base, :revision, :proposed, :error)",
        )?;
        for (path, file) in &self.files {
            // Neither in the team version nor proposed: nothing to know about it.
            if file.revision.is_none() && file.proposed.is_none() {
                continue;
            }
            insert_file.execute(named_params! {
                ":link_id": link_id,
                ":path": path,
                ":base": file.base,
                ":revision": file.revision,
                ":proposed": file.proposed,
                ":error": file.error,
            })?;
        }
        let mut insert_conflict = db.prepare_cached(
            "INSERT INTO sync_conflicts (link_id, path, field, base_value, local_value, team_value, team_author)
             VALUES (:link_id, :path, :field, :base, :local, :team, :team_author)",
        )?;
        for ConflictRecord {
            path,
            conflict,
            team_author,
        } in &self.conflicts
        {
            insert_conflict.execute(named_params! {
                ":link_id": link_id,
                ":path": path,
                ":field": conflict.field,
                ":base": conflict.base.to_string(),
                ":local": conflict.local.to_string(),
                ":team": conflict.team.to_string(),
                ":team_author": team_author,
            })?;
        }
        let proposal = self.proposal.as_ref();
        db.prepare_cached(
            "INSERT INTO sync_state (link_id, pulled_at, proposal_state, proposal_url, proposal_outdated)
             VALUES (:link_id, :pulled_at, :state, :url, :is_outdated)",
        )?
        .execute(named_params! {
            ":link_id": link_id,
            ":pulled_at": self.pulled_at,
            ":state": proposal.map(|proposal| proposal.state.to_db()),
            ":url": proposal.map(|proposal| &proposal.url),
            ":is_outdated": proposal.is_some_and(|proposal| proposal.is_outdated),
        })?;
        Ok(())
    }

    pub fn has_proposed_files(&self) -> bool {
        self.files.values().any(|file| file.proposed.is_some())
    }

    pub fn is_open(&self) -> bool {
        self.proposal
            .as_ref()
            .is_some_and(|proposal| proposal.state == ProposalState::Open)
    }

    /// Forgets the proposal and its content, e.g. once it's accepted.
    pub fn clear_proposal(&mut self) {
        self.proposal = None;
        for file in self.files.values_mut() {
            file.proposed = None;
        }
    }
}
