//! When the tickets entered and left the sprints and the chantiers, which the triggers of `2026-12-26_02-scope_history/up.sql`
//! record.

use rusqlite::{named_params, Connection};

use super::synced_tickets::SyncScope;
use crate::{database::models::DbTimestamp, errors::Result};

impl SyncScope {
    /// Its kind in `ticket_stays` and in `scope_records`.
    pub(super) fn record_kind(&self) -> &'static str {
        match self {
            Self::Chantier { .. } => "chantier",
            Self::Sprint { .. } => "sprint",
        }
    }
}

/// Starts the record of `scope` again if Notion just gave all its tickets for the first time since they're synced, at
/// `now`: they were in it before, but since when isn't known. Nor is it for those new to todai, in their other places.
pub(super) fn note_full_read(db: &Connection, scope: &SyncScope, now: DbTimestamp) -> Result<()> {
    let is_first = db
        .prepare_cached(
            "UPDATE scope_records SET started_at = :now, is_read = 1
             WHERE kind = :kind AND group_id = :id AND NOT is_read",
        )?
        .execute(named_params! { ":now": now, ":kind": scope.record_kind(), ":id": scope.id() })?
        > 0;
    if !is_first {
        return Ok(());
    }
    // Their previous stays, e.g. until the synchronization was stopped, are a part of the one that isn't known
    db.prepare_cached(
        "DELETE FROM ticket_stays
         WHERE kind = :kind AND group_id = :id AND left_at IS NOT NULL
             AND ticket_id IN (
                 SELECT ticket_id FROM ticket_stays WHERE kind = :kind AND group_id = :id AND left_at IS NULL
             )",
    )?
    .execute(named_params! { ":kind": scope.record_kind(), ":id": scope.id() })?;
    db.prepare_cached(
        "UPDATE ticket_stays SET joined_at = NULL
         WHERE left_at IS NULL AND joined_at IS NOT NULL AND kind = :kind AND group_id = :id",
    )?
    .execute(named_params! { ":kind": scope.record_kind(), ":id": scope.id() })?;
    db.prepare_cached(
        "UPDATE ticket_stays SET joined_at = NULL
         WHERE left_at IS NULL AND joined_at = :now
             AND NOT EXISTS (
                 SELECT 1 FROM ticket_stays AS other
                 WHERE other.ticket_id = ticket_stays.ticket_id AND other.kind = ticket_stays.kind
                     AND other.left_at IS NOT NULL
             )",
    )?
    .execute(named_params! { ":now": now })?;
    Ok(())
}

#[cfg(test)]
#[path = "scope_history_tests.rs"]
mod tests;
