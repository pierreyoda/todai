use std::collections::HashMap;

use jiff::Timestamp;
use rusqlite::{named_params, Connection};
use tauri::State;
use uuid::Uuid;

use crate::{
    commands::{
        sprint_offers::is_left,
        sprints::{today, IS_FROM_NOTION},
        synced_tickets::{self, SyncScope},
        ticket_statuses::{self, Meaning},
        tickets::{Me, TicketFilter},
    },
    database::models::{DbChantier, DbColor, DbSprint},
    errors::{Result, TodaiError},
    models::core::{
        Chantier, ChantierFields, Day, LinkedPage, Progress, ProgressState, Sprint, SprintFields,
        WeightCount,
    },
    state::AppState,
};

/// `text` trimmed, or `None` if it's blank.
fn filled(text: Option<&str>) -> Option<&str> {
    text.map(str::trim).filter(|text| !text.is_empty())
}

fn validate_name<'a>(kind: &str, name: &'a str) -> Result<&'a str> {
    filled(Some(name))
        .ok_or_else(|| TodaiError::CommandError(format!("{kind} name cannot be empty")))
}

pub(super) fn not_found(kind: &str, id: &str) -> TodaiError {
    TodaiError::CommandError(format!("{kind} {id} not found"))
}

/// The weight of a row of `tickets`, as SQL: its points, or `NULL` if it has none.
pub(super) const WEIGHT: &str =
    "CASE tickets.estimate_unit WHEN 'points' THEN tickets.estimate END";

/// How far a row of `tickets` is, as SQL, for `progress_state` to read. `is_one_of` tells if its status in Notion is among
/// some names, from the SQL that lists those that `ticket_statuses::told_apart` gives as the parameter `param`.
pub(super) fn state_of(param: &str, is_one_of: impl Fn(&str) -> String) -> String {
    let is_cancelled = is_one_of(&ticket_statuses::names(param, Meaning::Cancelled));
    let is_almost_done = is_one_of(&ticket_statuses::names(param, Meaning::AlmostDone));
    format!(
        "CASE
             WHEN {is_cancelled} THEN 4
             WHEN completed_at IS NOT NULL THEN 0
             WHEN {is_almost_done} THEN 1
             WHEN started_at IS NOT NULL THEN 2
             ELSE 3
         END"
    )
}

/// Whether the status in Notion of a row of `tickets` is one of `names`, as SQL.
pub(super) fn has_status(names: &str) -> String {
    format!(
        "EXISTS (
             SELECT 1 FROM ticket_links
             WHERE ticket_id = tickets.id AND notion_id = tickets.notion_page_id
                 AND json_extract(snapshot, '$.data.status.name') IN ({names})
         )"
    )
}

/// What `state_of` tells.
pub(super) fn progress_state(state: u8) -> ProgressState {
    match state {
        0 => ProgressState::Completed,
        1 => ProgressState::AlmostDone,
        2 => ProgressState::Started,
        4 => ProgressState::Cancelled,
        _ => ProgressState::Left,
    }
}

/// What tickets are grouped by to tell its progress.
#[derive(Clone, Copy)]
enum Group {
    Sprint,
    Chantier,
}

/// The progress of each `group` that has non-deleted tickets, by its ID.
fn progress_by(db: &Connection, group: Group) -> Result<HashMap<String, Progress>> {
    // Tickets are found through `idx_tickets_sprint` or `idx_tickets_chantier`.
    let id = match group {
        Group::Sprint => "sprint_id",
        Group::Chantier => "chantier_id",
    };
    let mut statement = db.prepare_cached(&format!(
        "SELECT {id} AS group_id, {WEIGHT} AS weight, COUNT(*) AS count,
             {} AS state
         FROM tickets
         WHERE {id} IS NOT NULL AND deleted_at IS NULL
         GROUP BY group_id, state, weight
         ORDER BY group_id, state, weight",
        state_of("?1", has_status)
    ))?;
    let mut rows = statement.query([ticket_statuses::told_apart(db)?])?;
    let mut groups = HashMap::<String, Progress>::new();
    while let Some(row) = rows.next()? {
        let tickets = WeightCount {
            state: progress_state(row.get("state")?),
            weight: row.get("weight")?,
            count: row.get("count")?,
        };
        groups.entry(row.get("group_id")?).or_default().add(tickets);
    }
    Ok(groups)
}

/// Lists the non-deleted sprints with the progress of their non-deleted tickets, the soonest first.
#[tauri::command]
pub async fn list_sprints(state: State<'_, AppState>) -> Result<Vec<Sprint>> {
    let me = Me::load(&state.app_db())?;
    query_sprints(&*state.db()?, &me, &today()?)
}

pub(super) fn query_sprints(db: &Connection, me: &Me, today: &Day) -> Result<Vec<Sprint>> {
    // Tickets are found through `idx_tickets_sprint`.
    let mut statement = db.prepare_cached(&format!(
        "SELECT sprints.*, COUNT(CASE WHEN {} THEN 1 END) AS left_count
         FROM (SELECT *, {IS_FROM_NOTION} AS is_from_notion FROM sprints WHERE deleted_at IS NULL) AS sprints
         LEFT JOIN tickets ON tickets.sprint_id = sprints.id AND tickets.deleted_at IS NULL
         GROUP BY sprints.id
         ORDER BY sprints.start_day, sprints.end_day, sprints.id",
        is_left()
    ))?;
    let mut progress = progress_by(db, Group::Sprint)?;
    let told_apart = ticket_statuses::told_apart(db)?;
    let [login, user_id] = TicketFilter::params_of(me);
    let rows = statement
        .query_and_then([&login, &user_id, &today.raw, &told_apart], |row| {
            let is_from_notion = row.get("is_from_notion")?;
            let left_count = row.get("left_count")?;
            let sprint = DbSprint::from_row(row)?;
            let progress = progress.remove(&sprint.id).unwrap_or_default();
            Sprint::new(sprint, progress, left_count, is_from_notion)
        })?
        .collect();
    rows
}

/// Creates a sprint, returning its ID. Its name can't be blank, nor its end be before its start.
#[tauri::command]
pub async fn create_sprint(state: State<'_, AppState>, sprint: SprintFields) -> Result<String> {
    let db = state.db()?;
    create_sprint_row(&db, &sprint, Timestamp::now().as_second())
}

fn create_sprint_row(db: &Connection, sprint: &SprintFields, now: i64) -> Result<String> {
    let id = Uuid::now_v7().to_string();
    validate_days(sprint)?;
    db.prepare_cached(
        "INSERT INTO sprints (id, name, goal, start_day, end_day, created_at, updated_at)
         VALUES (:id, :name, :goal, :start_day, :end_day, :now, :now)",
    )?
    .execute(named_params! {
        ":id": id,
        ":name": validate_name("Sprint", &sprint.name)?,
        ":goal": filled(sprint.goal.as_deref()),
        ":start_day": sprint.start_day.raw,
        ":end_day": sprint.end_day.raw,
        ":now": now,
    })?;
    Ok(id)
}

/// Replaces the fields of a non-deleted sprint, with the same rules as `create_sprint`. Its tickets keep their days,
/// even those outside of its new ones. The name and the days of one linked to Notion are kept: they come from there.
#[tauri::command]
pub async fn update_sprint(
    state: State<'_, AppState>,
    id: String,
    sprint: SprintFields,
) -> Result<()> {
    let db = state.db()?;
    update_sprint_row(&db, &id, &sprint, Timestamp::now().as_second())
}

fn update_sprint_row(db: &Connection, id: &str, sprint: &SprintFields, now: i64) -> Result<()> {
    validate_days(sprint)?;
    let updated = db
        .prepare_cached(
            "UPDATE sprints
                 SET name = CASE WHEN notion_page_id IS NULL THEN :name ELSE name END,
                     goal = :goal,
                     start_day = CASE WHEN notion_page_id IS NULL THEN :start_day ELSE start_day END,
                     end_day = CASE WHEN notion_page_id IS NULL THEN :end_day ELSE end_day END,
                     updated_at = :now,
                     updated_by = NULL
                 WHERE id = :id AND deleted_at IS NULL",
        )?
        .execute(named_params! {
            ":id": id,
            ":name": validate_name("Sprint", &sprint.name)?,
            ":goal": filled(sprint.goal.as_deref()),
            ":start_day": sprint.start_day.raw,
            ":end_day": sprint.end_day.raw,
            ":now": now,
        })?;
    if updated == 0 {
        return Err(not_found("Sprint", id));
    }
    Ok(())
}

fn validate_days(sprint: &SprintFields) -> Result<()> {
    if sprint.end_day < sprint.start_day {
        return Err(TodaiError::CommandError(
            "The sprint ends before it starts".into(),
        ));
    }
    Ok(())
}

/// Deletes a sprint, keeping its row. Its tickets stay, without a sprint: their reference to it is ignored. Refused if it
/// comes from Notion, which would give it again.
#[tauri::command]
pub async fn delete_sprint(state: State<'_, AppState>, id: String) -> Result<()> {
    let mut db = state.db()?;
    delete_synced_sprint(&mut db, &id, Timestamp::now().as_second())
}

/// As `delete_sprint_row`, once its tickets aren't synced anymore.
fn delete_synced_sprint(db: &mut Connection, id: &str, now: i64) -> Result<()> {
    let transaction = db.transaction()?;
    synced_tickets::stop(&transaction, &[SyncScope::Sprint { id: id.into() }], now)?;
    delete_sprint_row(&transaction, id, now)?;
    transaction.commit()?;
    Ok(())
}

fn delete_sprint_row(db: &Connection, id: &str, now: i64) -> Result<()> {
    let deleted = db
        .prepare_cached(&format!(
            "UPDATE sprints
                 SET notion_page_id = NULL, deleted_at = :now, updated_at = :now, updated_by = NULL
                 WHERE id = :id AND deleted_at IS NULL AND NOT {IS_FROM_NOTION}",
        ))?
        .execute(named_params! { ":id": id, ":now": now })?;
    if deleted == 0 {
        return Err(TodaiError::CommandError(format!(
            "Sprint {id} not found, or deleted from Notion only"
        )));
    }
    Ok(())
}

/// Lists the non-deleted chantiers with the progress of their non-deleted tickets, sorted by name.
#[tauri::command]
pub async fn list_chantiers(state: State<'_, AppState>) -> Result<Vec<Chantier>> {
    let db = state.db()?;
    query_chantiers(&db)
}

fn query_chantiers(db: &Connection) -> Result<Vec<Chantier>> {
    let mut statement = db.prepare_cached(
        "SELECT chantiers.*, chantier_pages.snapshot, chantier_pages.fetch_error
         FROM chantiers
         LEFT JOIN chantier_pages ON chantier_pages.page_id = chantiers.notion_page_id
         WHERE chantiers.deleted_at IS NULL
         ORDER BY chantiers.name COLLATE NOCASE, chantiers.id",
    )?;
    let mut progress = progress_by(db, Group::Chantier)?;
    let rows = statement
        .query_and_then([], |row| {
            let page_id: Option<String> = row.get("notion_page_id")?;
            let snapshot: Option<String> = row.get("snapshot")?;
            let fetch_error: Option<String> = row.get("fetch_error")?;
            let notion = page_id
                .map(|id| LinkedPage::new(id, snapshot.as_deref(), fetch_error.as_deref()))
                .transpose()?;
            let chantier = DbChantier::from_row(row)?;
            let progress = progress.remove(&chantier.id).unwrap_or_default();
            Chantier::new(chantier, progress, notion)
        })?
        .collect();
    rows
}

/// Creates a chantier, returning its ID. Its name can't be blank.
#[tauri::command]
pub async fn create_chantier(
    state: State<'_, AppState>,
    chantier: ChantierFields,
) -> Result<String> {
    let db = state.db()?;
    create_chantier_row(&db, chantier, Timestamp::now().as_second())
}

fn create_chantier_row(db: &Connection, chantier: ChantierFields, now: i64) -> Result<String> {
    let id = Uuid::now_v7().to_string();
    db.prepare_cached(
        "INSERT INTO chantiers (id, name, description, color, created_at, updated_at)
         VALUES (:id, :name, :description, :color, :now, :now)",
    )?
    .execute(named_params! {
        ":id": id,
        ":name": validate_name("Chantier", &chantier.name)?,
        ":description": filled(chantier.description.as_deref()),
        ":color": DbColor::from(chantier.color),
        ":now": now,
    })?;
    Ok(id)
}

/// Replaces the fields of a non-deleted chantier, with the same rules as `create_chantier`. The name of one linked to
/// Notion is kept: it comes from there.
#[tauri::command]
pub async fn update_chantier(
    state: State<'_, AppState>,
    id: String,
    chantier: ChantierFields,
) -> Result<()> {
    let db = state.db()?;
    update_chantier_row(&db, &id, chantier, Timestamp::now().as_second())
}

fn update_chantier_row(
    db: &Connection,
    id: &str,
    chantier: ChantierFields,
    now: i64,
) -> Result<()> {
    let updated = db
        .prepare_cached(
            "UPDATE chantiers
                 SET name = CASE WHEN notion_page_id IS NULL THEN :name ELSE name END,
                     description = :description,
                     -- Its notes make it one of the user, if a sprint added it
                     from_sprint = CASE WHEN description IS :description THEN from_sprint ELSE 0 END,
                     dismissed_at = CASE WHEN description IS :description THEN dismissed_at END,
                     color = :color,
                     updated_at = :now,
                     updated_by = NULL
                 WHERE id = :id AND deleted_at IS NULL",
        )?
        .execute(named_params! {
            ":id": id,
            ":name": validate_name("Chantier", &chantier.name)?,
            ":description": filled(chantier.description.as_deref()),
            ":color": DbColor::from(chantier.color),
            ":now": now,
        })?;
    if updated == 0 {
        return Err(not_found("Chantier", id));
    }
    Ok(())
}

/// Completes a non-deleted chantier, keeping when it first was if it already is, or reopens it. Its tickets stay as
/// they are. Refused if it's linked to Notion, whose status tells it.
#[tauri::command]
pub async fn toggle_chantier(
    state: State<'_, AppState>,
    id: String,
    completed: bool,
) -> Result<()> {
    let db = state.db()?;
    toggle_chantier_row(&db, &id, completed, Timestamp::now().as_second())
}

fn toggle_chantier_row(db: &Connection, id: &str, completed: bool, now: i64) -> Result<()> {
    let updated = db
        .prepare_cached(
            "UPDATE chantiers
                 SET completed_at = CASE WHEN :completed THEN COALESCE(completed_at, :now) END,
                     updated_at = :now,
                     updated_by = NULL
                 WHERE id = :id AND deleted_at IS NULL AND notion_page_id IS NULL",
        )?
        .execute(named_params! { ":id": id, ":completed": completed, ":now": now })?;
    if updated == 0 {
        return Err(TodaiError::CommandError(format!(
            "Chantier {id} not found, or completed from Notion only"
        )));
    }
    Ok(())
}

/// Deletes a chantier, keeping its row. Its tickets stay, without a chantier: their reference to it is ignored. If they're
/// synced from Notion, those that nobody used are deleted, as with `stop_ticket_sync`.
#[tauri::command]
pub async fn delete_chantier(state: State<'_, AppState>, id: String) -> Result<()> {
    let mut db = state.db()?;
    let transaction = db.transaction()?;
    let now = Timestamp::now().as_second();
    let scope = SyncScope::Chantier { id: id.clone() };
    synced_tickets::stop(&transaction, &[scope], now)?;
    delete_chantier_row(&transaction, &id, now)?;
    transaction.commit()?;
    Ok(())
}

fn delete_chantier_row(db: &Connection, id: &str, now: i64) -> Result<()> {
    let deleted = db
        .prepare_cached(
            // For the team too, even if it was dismissed
            "UPDATE chantiers
                 SET dismissed_at = NULL, deleted_at = :now, updated_at = :now, updated_by = NULL
                 WHERE id = :id AND deleted_at IS NULL",
        )?
        .execute(named_params! { ":id": id, ":now": now })?;
    if deleted == 0 {
        return Err(not_found("Chantier", id));
    }
    Ok(())
}

#[cfg(test)]
pub(super) mod tests {
    use serde_json::json;

    use super::*;
    use crate::{
        commands::ticket_statuses::tests::{cancel, pick, with_release},
        database::{open_test_database, WORKSPACE},
    };

    const NOW: i64 = 1_800_000_000;

    pub(in crate::commands) fn query(db: &Connection) -> Vec<Sprint> {
        query_sprints(db, &Me::default(), &today().unwrap()).unwrap()
    }

    pub(in crate::commands) fn stop_and_delete(db: &mut Connection, id: &str) {
        delete_synced_sprint(db, id, NOW).unwrap();
    }

    pub(in crate::commands) fn update_notes(db: &Connection, id: &str, notes: Option<&str>) {
        let fields = json!({ "name": "N", "description": notes, "color": "#3B82F6" });
        update_chantier_row(db, id, serde_json::from_value(fields).unwrap(), NOW).unwrap();
    }

    pub(in crate::commands) fn delete(db: &Connection, id: &str) -> Result<()> {
        delete_sprint_row(db, id, NOW)
    }

    fn sprint(name: &str, start_day: &str, end_day: &str) -> SprintFields {
        serde_json::from_value(
            json!({ "name": name, "goal": null, "startDay": start_day, "endDay": end_day }),
        )
        .unwrap()
    }

    fn chantier(name: &str) -> ChantierFields {
        serde_json::from_value(
            json!({ "name": name, "description": " About it ", "color": "#3B82F6" }),
        )
        .unwrap()
    }

    /// A ticket on `column` (`sprint_id` or `chantier_id`).
    fn insert_ticket(db: &Connection, column: &str, id: &str, completed: bool, deleted: bool) {
        db.execute(
            &format!(
                "INSERT INTO tickets (id, title, {column}, position, completed_at, deleted_at, created_at, updated_at)
                 VALUES (?1, 'T', ?2, '80', ?3, ?4, 0, 0)"
            ),
            rusqlite::params![
                Uuid::now_v7().to_string(),
                id,
                completed.then_some(1),
                deleted.then_some(1)
            ],
        )
        .unwrap();
    }

    fn sprint_names(db: &Connection) -> Vec<String> {
        let sprints = query_sprints(db, &Me::default(), &today().unwrap())
            .unwrap()
            .into_iter();
        sprints.map(|sprint| sprint.name).collect()
    }

    #[test]
    fn sprints_are_listed_by_start_with_the_progress_of_their_tickets() {
        let db = open_test_database(&WORKSPACE);
        create_sprint_row(&db, &sprint("Later", "2027-01-18", "2027-01-29"), NOW).unwrap();
        let id =
            create_sprint_row(&db, &sprint(" Sooner ", "2027-01-04", "2027-01-15"), NOW).unwrap();
        for (completed, deleted) in [(false, false), (true, false), (true, false), (true, true)] {
            insert_ticket(&db, "sprint_id", &id, completed, deleted);
        }

        let sprints = query_sprints(&db, &Me::default(), &today().unwrap()).unwrap();
        assert_eq!(sprint_names(&db), ["Sooner", "Later"]);
        let json = serde_json::to_value(&sprints[0]).unwrap();
        assert_eq!(json["startDay"], "2027-01-04");
        assert_eq!(
            (&json["count"], &json["completedCount"]),
            (&json!(3), &json!(2))
        );
        assert_eq!((sprints[1].progress.count, &sprints[1].goal), (0, &None));
    }

    #[test]
    fn a_sprint_cannot_end_before_it_starts_nor_have_a_blank_name() {
        let db = open_test_database(&WORKSPACE);
        let id =
            create_sprint_row(&db, &sprint("One day", "2027-01-04", "2027-01-04"), NOW).unwrap();
        for refused in [
            sprint("Reversed", "2027-01-04", "2027-01-03"),
            sprint("  ", "2027-01-04", "2027-01-15"),
        ] {
            assert!(create_sprint_row(&db, &refused, NOW).is_err());
            assert!(update_sprint_row(&db, &id, &refused, NOW).is_err());
        }
        assert_eq!(sprint_names(&db), ["One day"]);
    }

    /// Makes a change at a given time.
    type Change<'a> = &'a dyn Fn(i64) -> Result<()>;

    #[test]
    fn changes_are_the_users_until_the_next_synchronization() {
        let db = open_test_database(&WORKSPACE);
        let sprint_id =
            create_sprint_row(&db, &sprint("S", "2027-01-04", "2027-01-15"), 0).unwrap();
        let chantier_id = create_chantier_row(&db, chantier("C"), 0).unwrap();
        let pulled = "UPDATE sprints SET updated_by = 'octocat'; UPDATE chantiers SET updated_by = 'octocat';";
        let last_change = |table: &str| -> (i64, Option<String>) {
            let query = format!("SELECT updated_at, updated_by FROM {table}");
            db.query_row(&query, [], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap()
        };
        let changes: [(&str, Change); 5] = [
            ("sprints", &|now| {
                update_sprint_row(
                    &db,
                    &sprint_id,
                    &sprint("S2", "2027-01-05", "2027-01-15"),
                    now,
                )
            }),
            ("sprints", &|now| delete_sprint_row(&db, &sprint_id, now)),
            ("chantiers", &|now| {
                update_chantier_row(&db, &chantier_id, chantier("C2"), now)
            }),
            ("chantiers", &|now| {
                toggle_chantier_row(&db, &chantier_id, true, now)
            }),
            ("chantiers", &|now| {
                delete_chantier_row(&db, &chantier_id, now)
            }),
        ];
        for ((table, change), now) in changes.into_iter().zip(1..) {
            db.execute_batch(pulled).unwrap();
            change(now).unwrap();
            assert_eq!(last_change(table), (now, None));
        }
        // Both are deleted now
        for (table, change) in changes {
            assert!(change(NOW).is_err(), "{table}");
        }
        assert_eq!(sprint_names(&db), Vec::<String>::new());
        assert_eq!(query_chantiers(&db).unwrap().len(), 0);
    }

    #[test]
    fn the_name_and_the_completion_of_a_linked_chantier_come_from_notion() {
        let db = open_test_database(&WORKSPACE);
        let id = create_chantier_row(&db, chantier("Export"), NOW).unwrap();
        assert_eq!(query_chantiers(&db).unwrap()[0].notion, None);
        let page = "0b7c1f7a2f0e4a579d6c3f1f0c5a9e22";
        db.execute("UPDATE chantiers SET notion_page_id = ?1", [page])
            .unwrap();
        let mut fields = chantier("Other");
        fields.description = Some("Notes".into());
        update_chantier_row(&db, &id, fields, NOW).unwrap();
        assert!(toggle_chantier_row(&db, &id, true, NOW).is_err());

        let listed = query_chantiers(&db).unwrap().remove(0);
        assert_eq!((&*listed.name, listed.completed_at), ("Export", None));
        assert_eq!(listed.description.as_deref(), Some("Notes"));
        let linked = LinkedPage {
            page_id: page.into(),
            url: format!("https://www.notion.so/{page}"),
            page: None,
            is_available: true,
        };
        assert_eq!(listed.notion, Some(linked));
        db.execute(
            "INSERT INTO chantier_pages (page_id, fetched_at, fetch_error) VALUES (?1, 0, 'no_access')",
            [page],
        )
        .unwrap();
        let listed = query_chantiers(&db).unwrap().remove(0);
        assert!(!listed.from_sprint && !listed.notion.unwrap().is_available);
        db.execute("UPDATE chantiers SET from_sprint = 1", [])
            .unwrap();
        assert!(query_chantiers(&db).unwrap()[0].from_sprint);
    }

    #[test]
    fn a_chantier_counts_its_tickets_in_progress() {
        let db = open_test_database(&WORKSPACE);
        let id = create_chantier_row(&db, chantier("Export"), NOW).unwrap();
        for (completed, deleted) in [(false, false), (false, false), (true, false), (false, true)] {
            insert_ticket(&db, "chantier_id", &id, completed, deleted);
        }
        let started_count = || {
            let json = serde_json::to_value(&query_chantiers(&db).unwrap()[0]).unwrap();
            json["startedCount"].clone()
        };
        assert_eq!(started_count(), json!(0));
        // Neither the completed one, which keeps when it was started, nor the deleted one
        db.execute("UPDATE tickets SET started_at = 1", []).unwrap();
        assert_eq!(started_count(), json!(2));
    }

    #[test]
    fn the_almost_done_tickets_are_counted_apart() {
        let (db, _) = with_release();
        let chantier_id = create_chantier_row(&db, chantier("Export"), NOW).unwrap();
        let sprint_id =
            create_sprint_row(&db, &sprint("Sprint", "2020-01-06", "2020-01-10"), NOW).unwrap();
        // Their status in Notion, whether they're started and completed, and whether they're synced
        for (index, (status, started, completed, synced)) in [
            ("STABLE", true, false, true),
            // In the "To do" group there
            ("PREPROD CHECK", false, false, true),
            ("STABLE", true, true, true),
            ("PREPROD KO", true, false, true),
            ("Doing", true, false, true),
            ("Later", false, false, true),
            // Only linked to its page
            ("STABLE", true, false, false),
        ]
        .into_iter()
        .enumerate()
        {
            let id = format!("t{index}");
            let page = format!("{index:032}");
            db.execute(
                "INSERT INTO tickets
                     (id, title, chantier_id, sprint_id, position, started_at, completed_at, notion_page_id, created_at,
                      updated_at)
                 VALUES (?1, 'T', ?2, ?3, '80', ?4, ?5, ?6, 0, 0)",
                rusqlite::params![
                    id,
                    chantier_id,
                    sprint_id,
                    started.then_some(1),
                    completed.then_some(1),
                    synced.then_some(&page)
                ],
            )
            .unwrap();
            let snapshot = json!({ "v": 1, "data": { "status": { "name": status } } });
            db.execute(
                "INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, snapshot, created_at)
                 VALUES (?1, ?1, ?2, 'notion', ?2, ?3, 0)",
                [&id, &page, &snapshot.to_string()],
            )
            .unwrap();
        }

        let progress = || {
            let chantiers = query_chantiers(&db).unwrap();
            let chantier = chantiers.iter().find(|it| it.id == chantier_id).unwrap();
            let sprints = query_sprints(&db, &Me::default(), &today().unwrap()).unwrap();
            let sprint = sprints.iter().find(|it| it.id == sprint_id).unwrap();
            assert_eq!(chantier.progress, sprint.progress);
            let progress = &chantier.progress;
            assert_eq!((progress.count, progress.completed_count), (7, 1));
            (progress.almost_done_count, progress.started_count)
        };
        assert_eq!(progress(), (2, 3));
        pick(&db, &["ko"]);
        assert_eq!(progress(), (1, 3));
        pick(&db, &[]);
        assert_eq!(progress(), (0, 4));

        let left_count = || {
            let sprints = query_sprints(&db, &Me::default(), &today().unwrap()).unwrap();
            let sprint = sprints.iter().find(|it| it.id == sprint_id).unwrap();
            sprint.left_count
        };
        assert_eq!(left_count(), 6);
        // Neither the completed one nor the one in progress is counted anymore, nor left to move once the sprint ended
        cancel(&db, &["stable"]);
        assert_eq!(left_count(), 5);
        let chantiers = query_chantiers(&db).unwrap();
        let chantier = chantiers.iter().find(|it| it.id == chantier_id).unwrap();
        let Progress {
            count,
            completed_count,
            cancelled_count,
            ref weights,
            ..
        } = chantier.progress;
        assert_eq!((count, completed_count, cancelled_count), (5, 0, 2));
        let cancelled = weights
            .iter()
            .find(|it| it.state == ProgressState::Cancelled);
        assert_eq!(cancelled.unwrap().count, 2);
    }

    #[test]
    fn the_progress_tells_how_much_the_tickets_of_each_state_weigh() {
        let db = open_test_database(&WORKSPACE);
        let chantier_id = create_chantier_row(&db, chantier("Export"), NOW).unwrap();
        let empty_id = create_chantier_row(&db, chantier("Empty"), NOW).unwrap();
        let sprint_id =
            create_sprint_row(&db, &sprint("Sprint", "2020-01-06", "2020-01-10"), NOW).unwrap();
        // Their estimate, whether they're started, completed and deleted, and whether they're in the sprint
        for (index, (estimate, started, completed, deleted, in_sprint)) in [
            (Some((5, "points")), true, true, false, true),
            (Some((5, "points")), false, true, false, true),
            (Some((13, "points")), false, true, false, false),
            (None, false, true, false, true),
            (Some((5, "points")), true, false, false, true),
            // As without a weight
            (Some((30, "minutes")), false, false, false, true),
            (None, false, false, false, true),
            (Some((8, "points")), false, false, true, true),
        ]
        .into_iter()
        .enumerate()
        {
            db.execute(
                "INSERT INTO tickets
                     (id, title, chantier_id, sprint_id, position, estimate, estimate_unit, started_at, completed_at,
                      deleted_at, created_at, updated_at)
                 VALUES (?1, 'T', ?2, ?3, '80', ?4, ?5, ?6, ?7, ?8, 0, 0)",
                rusqlite::params![
                    format!("t{index}"),
                    chantier_id,
                    in_sprint.then_some(&sprint_id),
                    estimate.map(|(value, _)| value),
                    estimate.map(|(_, unit)| unit),
                    started.then_some(1),
                    completed.then_some(1),
                    deleted.then_some(1)
                ],
            )
            .unwrap();
        }

        let chantiers = query_chantiers(&db).unwrap();
        let of = |id: &str| serde_json::to_value(chantiers.iter().find(|it| it.id == id)).unwrap();
        let tickets = |state: &str, weight: Option<u32>, count: u32| json!({ "state": state, "weight": weight, "count": count });
        let progress = of(&chantier_id);
        assert_eq!(
            progress["weights"],
            json!([
                tickets("completed", None, 1),
                tickets("completed", Some(5), 2),
                tickets("completed", Some(13), 1),
                tickets("started", Some(5), 1),
                tickets("left", None, 2),
            ])
        );
        let counts = ["count", "completedCount", "startedCount"].map(|key| progress[key].clone());
        assert_eq!(counts, [7, 4, 1]);
        assert_eq!(
            (&of(&empty_id)["weights"], &of(&empty_id)["count"]),
            (&json!([]), &json!(0))
        );

        // Only its own tickets
        let sprint = &query(&db)[0];
        assert_eq!(
            (sprint.progress.count, sprint.progress.completed_count),
            (6, 3)
        );
        assert!(!sprint
            .progress
            .weights
            .iter()
            .any(|it| it.weight == Some(13)));
    }

    #[test]
    fn a_chantier_is_completed_once_and_can_be_reopened() {
        let db = open_test_database(&WORKSPACE);
        create_chantier_row(&db, chantier("beta"), NOW).unwrap();
        let id = create_chantier_row(&db, chantier("Alpha"), NOW).unwrap();
        insert_ticket(&db, "chantier_id", &id, true, false);
        insert_ticket(&db, "chantier_id", &id, false, false);
        let completed_at = || query_chantiers(&db).unwrap()[0].completed_at;

        toggle_chantier_row(&db, &id, true, NOW).unwrap();
        toggle_chantier_row(&db, &id, true, NOW + 60).unwrap();
        assert_eq!(completed_at().map(Timestamp::as_second), Some(NOW));
        let chantiers = query_chantiers(&db).unwrap();
        let names: Vec<&str> = chantiers.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Alpha", "beta"]);
        let json = serde_json::to_value(&chantiers[0]).unwrap();
        assert_eq!(
            (
                &json["color"],
                &json["description"],
                &json["count"],
                &json["completedCount"]
            ),
            (&json!("#3B82F6"), &json!("About it"), &json!(2), &json!(1))
        );

        toggle_chantier_row(&db, &id, false, NOW).unwrap();
        assert_eq!(completed_at(), None);
        assert!(create_chantier_row(&db, chantier(" "), NOW).is_err());
    }

    #[test]
    fn a_sprint_from_notion_keeps_its_name_and_its_days() {
        let db = open_test_database(&WORKSPACE);
        let id = create_sprint_row(&db, &sprint("S", "2027-01-04", "2027-01-15"), NOW).unwrap();
        db.execute_batch(
            "UPDATE sprints SET notion_page_id = '5e1f0a9c3b7d42868c1e9f0b2a4d6c8e';
             INSERT INTO notion_database (id, setup, sprints, created_at, updated_at) VALUES (1, '{}', '{}', 0, 0);",
        )
        .unwrap();
        let mut changed = sprint("Mine", "2027-01-05", "2027-01-16");
        changed.goal = Some("Ship it".into());
        update_sprint_row(&db, &id, &changed, NOW).unwrap();
        assert!(delete_sprint_row(&db, &id, NOW).is_err());
        let sprints = query_sprints(&db, &Me::default(), &today().unwrap()).unwrap();
        let kept = &sprints[0];
        assert_eq!((&*kept.name, kept.goal.as_deref()), ("S", Some("Ship it")));
        assert_eq!(kept.start_day.raw, "2027-01-04");
        assert_eq!(kept.end_day.raw, "2027-01-15");
        let notion = kept.notion.as_ref().unwrap();
        assert!(notion.is_available && notion.url.contains("5e1f0a9c"));
    }
}
