//! Sharing a workspace with a team, through a folder of JSON files in a storage all its members can access: see
//! `openspec/changes/team-sharing/design.md`.

pub mod files;
pub mod merge;
pub mod store;
#[cfg(test)]
mod testing;
