//! Where a team folder is: what todai asks of any storage, whatever it is (a GitHub repository, a bucket...).
//!
//! The *team version* is the content that all the members pull. A storage may have *proposals*: changes that wait to be
//! accepted into the team version (e.g. a pull request), at most one per linked workspace.

use std::{collections::BTreeMap, future::Future};

use serde::Serialize;
use thiserror::Error;

use super::{files::Login, summary::ItemSummary};

/// Why a storage couldn't do what was asked. Never contains a token.
#[derive(Serialize, Error, Debug, Clone, PartialEq, Eq)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum StorageProblem {
    /// `how` tells how to sign in.
    #[error("Sign in again to synchronize: {how}")]
    SignInNeeded { how: String },
    #[error("Access refused to {location}, to {operation}")]
    AccessRefused { location: String, operation: String },
    /// The user's organization asks to authorize their token first, at `url` if known: it expires within the hour, and
    /// isn't to log.
    #[error("The organization of {location} requires a single sign-on: authorize the GitHub CLI for it on GitHub")]
    SsoRequired {
        location: String,
        url: Option<String>,
    },
    #[error("{location} was not found")]
    NotFound { location: String },
    /// No connection, or the storage failed to answer.
    #[error("The team's storage is unreachable")]
    Offline,
    #[error("{message}")]
    Other { message: String },
}

pub type StorageResult<T> = Result<T, StorageProblem>;

/// The files of the team version. Their paths are relative to the team folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing {
    /// Tells the storage which version was listed, so that all its files are then read from the same one.
    pub version: String,
    /// The revision of each file, by path: a text that changes when the file's content does.
    pub revisions: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredFile {
    pub path: String,
    /// Of this content: possibly newer than the listed one, if the storage can't read a past version.
    pub revision: String,
    /// `None` if it isn't text.
    pub content: Option<String>,
}

/// A file that someone else changed in the user's proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Amendment {
    pub path: String,
    /// Its content as this workspace last published it, changed or not. `None` if it wasn't there, or isn't text.
    pub before: Option<String>,
    /// `None` if it isn't text.
    pub content: Option<String>,
}

/// The user's last proposal from this workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proposal {
    /// Never made any, or the storage has none.
    None,
    Open {
        /// Tells the storage which state of the proposal it was, as other people can change it.
        version: String,
        /// Where to see it.
        url: String,
    },
    /// It's in the team version.
    Accepted,
    /// It was closed without being accepted.
    Rejected { url: String },
}

/// What to do with the changes, in a storage that has proposals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishMode {
    /// Put them in the team version right away, if its rules allow it.
    Merge,
    /// Let someone review them first.
    Propose,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub content: String,
    /// The one its team version must still have: `None` for a file that must not be there yet.
    pub revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Publication {
    /// Of the `Listing` that the changes are based on.
    pub version: String,
    /// Of the open proposal that they replace, if there's one.
    pub proposal_version: Option<String>,
    /// All the changes that aren't in the team version, those already proposed included.
    pub changes: Vec<Change>,
    /// What they are, to describe them to a reviewer.
    pub summary: Vec<ItemSummary>,
    pub mode: PublishMode,
    /// Whom to ask for a review, if the changes are to be reviewed.
    pub reviewers: Vec<Login>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Published {
    /// The changes are in the team version, with the revision of each file by path.
    Merged { revisions: BTreeMap<String, String> },
    /// They wait in the proposal at `url`.
    Proposed {
        url: String,
        /// Why they weren't merged, or nobody was asked to review them, if that's what was asked.
        refusal: Option<String>,
    },
    /// Nothing is in the team version: a file doesn't have the expected revision anymore, or the proposal isn't in the
    /// expected state. To be tried again after a pull.
    Outdated,
}

pub trait Storage: Sync {
    /// Whether changes can wait to be accepted: if not, publishing always merges them.
    fn has_proposals(&self) -> bool;

    /// Lists the files of the team version: none if the folder doesn't exist yet.
    fn list(&self) -> impl Future<Output = StorageResult<Listing>> + Send;

    /// Reads the files at `paths` in the team version `version`. One that's gone since is left out.
    fn read(
        &self,
        version: &str,
        paths: &[String],
    ) -> impl Future<Output = StorageResult<Vec<StoredFile>>> + Send;

    fn proposal(&self) -> impl Future<Output = StorageResult<Proposal>> + Send;

    /// What other people changed in the open proposal `version` since this workspace last published it.
    fn amendments(
        &self,
        version: &str,
    ) -> impl Future<Output = StorageResult<Vec<Amendment>>> + Send;

    /// Publishes all the changes, or none of them.
    fn publish(
        &self,
        publication: &Publication,
    ) -> impl Future<Output = StorageResult<Published>> + Send;
}
