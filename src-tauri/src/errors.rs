use serde::{Serialize, Serializer};
use thiserror::Error;

use crate::team::storage::StorageProblem;

#[derive(Error, Debug)]
pub enum TodaiError {
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Logger error: {0}")]
    LoggerError(#[from] log::SetLoggerError),
    #[error("Database error: {0}")]
    DatabaseError(#[from] rusqlite::Error),
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    #[error("Date/time error: {0}")]
    DateTimeError(#[from] jiff::Error),
    #[error("Invalid day {0:?}: expected YYYY-MM-DD")]
    InvalidDay(String),
    #[error("Invalid color {0:?}: expected #RRGGBB")]
    InvalidColor(String),
    #[error("Invalid position {0:?}")]
    InvalidPosition(String),
    #[error("Invalid estimate: {0}")]
    InvalidEstimate(String),
    #[error("Invalid database: {0}")]
    InvalidDatabase(String),
    /// The path of a workspace's database, or of its backup, from before the current schema.
    #[error("{0} was made by a previous version of todai: its data is not transferred to the new format yet. The file is unchanged")]
    PreviousSchema(String),
    #[error("Invalid path: {0}")]
    InvalidPath(String),
    #[error("Invalid backup kind {0:?}")]
    InvalidBackupKind(String),
    #[error("Invalid link: {0}")]
    InvalidLink(String),
    #[error("No workspace database at {0}")]
    WorkspaceUnavailable(String),
    #[error("No workspace is open")]
    NoActiveWorkspace,
    #[error("The GitHub CLI (gh) was not found: install it, then sign in with `gh auth login`")]
    GhNotFound,
    #[error("GitHub CLI error: {0}")]
    GhCli(String),
    #[error("Keychain error: {0}")]
    Keychain(String),
    /// A value that a team folder can't have, e.g. an ID that isn't one.
    #[error("{0}")]
    InvalidTeamData(String),
    /// A file of the team folder that's ignored, with why.
    #[error("{path} is incorrect: {cause}")]
    InvalidTeamFile { path: String, cause: String },
    /// The version of the team folder's format.
    #[error("This team uses a newer version of todai (format {0}): update todai to synchronize")]
    NewerTeamFormat(u64),
    #[error("{0}")]
    Storage(#[from] StorageProblem),
    /// Nothing was changed since.
    #[error("The workspace or its team changed during the synchronization: try again")]
    LinkNotInUse,
    /// The team knows the user by their GitHub account.
    #[error("Connect this workspace to GitHub first: your team knows you by your GitHub username")]
    AccountNeeded,
    #[error(
        "The team knows you as {linked}, but this workspace is connected to GitHub as {connected}: confirm it in the team settings"
    )]
    OtherAccount { linked: String, connected: String },
    #[error("The team folder can't be synchronized: {0}")]
    TeamFolderChanged(String),
    #[error("The team folder keeps changing: try again in a moment")]
    TeamTooBusy,
    #[error("Command error: {0}")]
    CommandError(String),
}

/// Sent to the frontend as the error message of a rejected `invoke`.
impl Serialize for TodaiError {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        // Commands' errors are only serialized when returned to the frontend: log them here, once.
        log::error!("{self}");
        serializer.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, TodaiError>;
