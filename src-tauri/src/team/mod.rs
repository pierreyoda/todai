//! Sharing a workspace with a team, through a folder of JSON files in a storage all its members can access: see
//! `openspec/changes/team-sharing/design.md`.

#[cfg(test)]
mod contract;
pub mod files;
#[cfg(test)]
mod memory;
pub mod merge;
pub mod records;
pub mod storage;
pub mod store;
pub mod sync;
#[cfg(test)]
mod testing;
