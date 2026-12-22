//! GitHub's API, for the status of the pull requests and issues linked to tickets, and for the folders of teams.

pub mod client;
#[cfg(test)]
pub(crate) mod fake;
pub mod query;
#[cfg(test)]
pub(crate) mod real;
pub mod repository;
pub mod snapshot;
#[cfg(test)]
pub(crate) mod testing;

pub use client::{GitHub, TokenSource};
