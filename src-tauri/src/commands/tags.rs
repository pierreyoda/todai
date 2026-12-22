use std::collections::HashSet;

use jiff::Timestamp;
use rusqlite::{named_params, Connection};
use tauri::State;
use uuid::Uuid;

use crate::{
    database::models::{DbColor, DbTag},
    errors::{Result, TodaiError},
    models::core::{Color, Tag},
    state::AppState,
};

/// Trims `name`, which cannot be empty.
fn validate_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() {
        return Err(TodaiError::CommandError("Tag name cannot be empty".into()));
    }
    Ok(name)
}

fn tag_not_found(id: &str) -> TodaiError {
    TodaiError::CommandError(format!("Tag {id} not found"))
}

/// Lists the non-deleted tags, sorted by name, with their number of linked tickets.
#[tauri::command]
pub async fn list_tags(state: State<'_, AppState>) -> Result<Vec<Tag>> {
    let db = state.db()?;
    // Counted per tag through `idx_ticket_tags_tag`; deleted tickets keep their links, so they are excluded here.
    let mut statement = db.prepare_cached(
        "SELECT tags.*,
                (SELECT COUNT(*)
                     FROM ticket_tags
                     JOIN tickets ON tickets.id = ticket_tags.ticket_id
                     WHERE ticket_tags.tag_id = tags.id AND tickets.deleted_at IS NULL
                ) AS linked_tickets_count
         FROM tags
         WHERE deleted_at IS NULL
         ORDER BY name",
    )?;
    let rows = statement
        .query_and_then([], |row| {
            Ok((DbTag::from_row(row)?, row.get("linked_tickets_count")?))
        })?
        .collect::<Result<Vec<(DbTag, u32)>>>()?;
    rows.into_iter()
        .map(|(tag, linked_tickets_count)| {
            Ok(Tag {
                linked_tickets_count: Some(linked_tickets_count),
                ..tag.try_into()?
            })
        })
        .collect()
}

/// Creates a tag. `name` is trimmed, and cannot be empty.
#[tauri::command]
pub async fn create_tag(state: State<'_, AppState>, name: String, color: Color) -> Result<Tag> {
    let name = validate_name(&name)?;

    let db = state.db()?;
    let now = Timestamp::now().as_second();
    let tag = db
        .prepare_cached(
            "INSERT INTO tags (id, name, color, created_at, updated_at)
             VALUES (:id, :name, :color, :now, :now)
             RETURNING *",
        )?
        .query_and_then(
            named_params! {
                ":id": Uuid::now_v7().to_string(),
                ":name": name,
                ":color": DbColor::from(color),
                ":now": now,
            },
            DbTag::from_row,
        )?
        .next()
        .transpose()?
        .ok_or(rusqlite::Error::QueryReturnedNoRows)?;
    tag.try_into()
}

/// Updates a non-deleted tag's `name` and/or `color`, with the same rules as `create_tag`.
#[tauri::command]
pub async fn update_tag(
    state: State<'_, AppState>,
    id: String,
    name: Option<String>,
    color: Option<Color>,
) -> Result<Tag> {
    let name = name.as_deref().map(validate_name).transpose()?;

    let db = state.db()?;
    let now = Timestamp::now().as_second();
    let tag = db
        .prepare_cached(
            "UPDATE tags
                 SET name = COALESCE(:name, name),
                     color = COALESCE(:color, color),
                     updated_at = :now,
                     updated_by = NULL
                 WHERE id = :id AND deleted_at IS NULL
                 RETURNING *",
        )?
        .query_and_then(
            named_params! {
                ":id": id,
                ":name": name,
                ":color": color.map(DbColor::from),
                ":now": now,
            },
            DbTag::from_row,
        )?
        .next()
        .transpose()?
        .ok_or_else(|| tag_not_found(&id))?;
    tag.try_into()
}

/// Deletes a tag, keeping its row and links to tickets so that it can be restored.
#[tauri::command]
pub async fn delete_tag(state: State<'_, AppState>, id: String) -> Result<()> {
    let db = state.db()?;
    let now = Timestamp::now().as_second();
    let deleted = db
        .prepare_cached(
            "UPDATE tags
                 SET deleted_at = :now,
                     updated_at = :now,
                     updated_by = NULL
                 WHERE id = :id AND deleted_at IS NULL",
        )?
        .execute(named_params! { ":id": id, ":now": now })?;
    if deleted == 0 {
        return Err(tag_not_found(&id));
    }
    Ok(())
}

/// Replaces the tags of a non-deleted ticket with `tag_ids`, which must all be non-deleted tags.
///
/// Links to deleted tags are kept, so that restoring a tag restores it on its tickets.
#[tauri::command]
pub async fn set_ticket_tags(
    state: State<'_, AppState>,
    ticket_id: String,
    tag_ids: Vec<String>,
) -> Result<()> {
    let tag_ids: HashSet<String> = tag_ids.into_iter().collect();

    let mut db = state.db()?;
    let tx = db.transaction()?;
    let now = Timestamp::now().as_second();
    let touched = tx
        .prepare_cached(
            "UPDATE tickets SET updated_at = :now, updated_by = NULL WHERE id = :id AND deleted_at IS NULL",
        )?
        .execute(named_params! { ":id": ticket_id, ":now": now })?;
    if touched == 0 {
        return Err(TodaiError::CommandError(format!(
            "Ticket {ticket_id} not found"
        )));
    }
    replace_ticket_tags(&tx, &ticket_id, &tag_ids)?;
    tx.commit()?;
    Ok(())
}

/// Replaces the tags of the ticket `ticket_id` with `tag_ids`, as `set_ticket_tags`, leaving the ticket itself
/// unchanged. To call within a transaction: it fails halfway if one of `tag_ids` isn't a non-deleted tag.
pub(crate) fn replace_ticket_tags(
    db: &Connection,
    ticket_id: &str,
    tag_ids: &HashSet<String>,
) -> Result<()> {
    db.prepare_cached(
        "DELETE FROM ticket_tags
         WHERE ticket_id = ?1 AND tag_id IN (SELECT id FROM tags WHERE deleted_at IS NULL)",
    )?
    .execute([ticket_id])?;
    let mut insert = db.prepare_cached(
        "INSERT INTO ticket_tags (ticket_id, tag_id)
         SELECT ?1, id FROM tags WHERE id = ?2 AND deleted_at IS NULL",
    )?;
    for tag_id in tag_ids {
        if insert.execute([ticket_id, tag_id])? == 0 {
            return Err(tag_not_found(tag_id));
        }
    }
    Ok(())
}
