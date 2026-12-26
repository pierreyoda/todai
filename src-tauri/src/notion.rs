//! Notion's API, for the pages linked to tickets and those of chantiers, only to read them: with the personal access token of each workspace connected to Notion,
//! kept in the Keychain.

pub mod chantiers;
pub mod client;
pub mod rules;
pub mod setup;
pub mod snapshot;
pub mod sprints;
pub mod status_dates;
pub mod teams;
pub mod tickets;

pub use client::{Notion, KEYCHAIN_SERVICE};
