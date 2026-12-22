use jiff::Timestamp;
use rusqlite::{named_params, Connection, OptionalExtension};
use tauri::State;

use crate::{
    commands::team::active_link,
    database::models::{DbNote, DbTeamNote},
    errors::{Result, TodaiError},
    models::core::{Day, Note, TeamNote},
    state::AppState,
    team::{files::Login, sync},
};

/// The note of `day`, if it has one.
#[tauri::command]
pub async fn get_note(state: State<'_, AppState>, day: Day) -> Result<Option<Note>> {
    let db = state.db()?;
    query_note(&db, &day)
}

/// The notes from `start` to `end` (inclusive), by day.
#[tauri::command]
pub async fn list_notes_between(
    state: State<'_, AppState>,
    start: Day,
    end: Day,
) -> Result<Vec<Note>> {
    check_order(&start, &end)?;
    let db = state.db()?;
    query_notes_between(&db, &start, &end)
}

/// The notes that teammates share, from `start` to `end` (inclusive), by day then by author: none if the workspace is
/// local.
#[tauri::command]
pub async fn list_team_notes_between(
    state: State<'_, AppState>,
    start: Day,
    end: Day,
) -> Result<Vec<TeamNote>> {
    check_order(&start, &end)?;
    let Some(login) = team_login(&state)? else {
        return Ok(Vec::new());
    };
    query_team_notes_between(&*state.db()?, &login, &start, &end)
}

/// The months having notes, those of teammates included, as `YYYY-MM`, most recent first.
#[tauri::command]
pub async fn list_note_months(state: State<'_, AppState>) -> Result<Vec<String>> {
    let login = team_login(&state)?;
    let db = state.db()?;
    query_note_months(&db, login.as_ref())
}

/// Saves `content` as the note of `day`, as typed (not trimmed), and returns it. A blank `content` deletes the note
/// instead, returning `None`: days without a note have no row.
///
/// Saving the same content again leaves its `updated_at` unchanged.
#[tauri::command]
pub async fn save_note(
    state: State<'_, AppState>,
    day: Day,
    content: String,
) -> Result<Option<Note>> {
    let db = state.db()?;
    save_note_row(&db, &day, &content, Timestamp::now().as_second())
}

/// Shares the note of `day` with the team, or stops sharing it: for the next push to publish it, or to remove it from
/// the team folder. Returns it, `None` if there's no note.
#[tauri::command]
pub async fn set_note_shared(
    state: State<'_, AppState>,
    day: Day,
    shared: bool,
) -> Result<Option<Note>> {
    set_shared(&*state.db()?, &day, shared)
}

/// Whether the note of `day` is already in the team folder, or in the user's open pull request, as of the last
/// synchronization: teammates can then have a copy of it, and GitHub keeps it even once it isn't shared anymore.
#[tauri::command]
pub async fn is_note_published(state: State<'_, AppState>, day: Day) -> Result<bool> {
    let Some(located) = active_link(&state.app_db())? else {
        return Ok(false);
    };
    sync::is_note_published(&*state.db()?, &located.link, &day)
}

fn check_order(start: &Day, end: &Day) -> Result<()> {
    if start > end {
        return Err(TodaiError::CommandError(format!(
            "Start day {} is after end day {}",
            start.raw, end.raw
        )));
    }
    Ok(())
}

/// Who the user is in the team of the active workspace: `None` if it's local. It can then still have notes of
/// teammates, from a team it left.
fn team_login(state: &AppState) -> Result<Option<Login>> {
    let located = active_link(&state.app_db())?;
    Ok(located.map(|located| located.link.member.login))
}

fn query_note(db: &Connection, day: &Day) -> Result<Option<Note>> {
    db.prepare_cached("SELECT * FROM notes WHERE day = ?1")?
        .query_row([&day.raw], DbNote::from_row)
        .optional()?
        .map(Note::try_from)
        .transpose()
}

fn query_notes_between(db: &Connection, start: &Day, end: &Day) -> Result<Vec<Note>> {
    db.prepare_cached("SELECT * FROM notes WHERE day BETWEEN ?1 AND ?2 ORDER BY day")?
        .query_map([&start.raw, &end.raw], DbNote::from_row)?
        .map(|note| Note::try_from(note?))
        .collect()
}

/// `login` is the user's: a teammate's notes are never theirs, even if they had this account before.
fn query_team_notes_between(
    db: &Connection,
    login: &Login,
    start: &Day,
    end: &Day,
) -> Result<Vec<TeamNote>> {
    db.prepare_cached(
        "SELECT * FROM team_notes
         WHERE day BETWEEN :start AND :end AND author <> :login
         ORDER BY day, author",
    )?
    .query_map(
        named_params! { ":start": start.raw, ":end": end.raw, ":login": login.as_str() },
        DbTeamNote::from_row,
    )?
    .map(|note| TeamNote::try_from(note?))
    .collect()
}

/// `login` is the user's in the team: without one, only their own notes count.
fn query_note_months(db: &Connection, login: Option<&Login>) -> Result<Vec<String>> {
    // `day` is YYYY-MM-DD: its first 7 characters are the month. Both are covered by their primary key.
    let months = db
        .prepare_cached(
            "SELECT substr(day, 1, 7) AS month FROM notes
             UNION
             SELECT substr(day, 1, 7) FROM team_notes WHERE author <> ?1
             ORDER BY month DESC",
        )?
        // Nothing differs from `NULL`
        .query_map([login.map(Login::as_str)], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(months)
}

fn set_shared(db: &Connection, day: &Day, shared: bool) -> Result<Option<Note>> {
    // Its text doesn't change, nor thus when it was edited.
    db.prepare_cached("UPDATE notes SET shared = ?2 WHERE day = ?1")?
        .execute(rusqlite::params![day.raw, shared])?;
    query_note(db, day)
}

fn save_note_row(db: &Connection, day: &Day, content: &str, now: i64) -> Result<Option<Note>> {
    if content.trim().is_empty() {
        db.prepare_cached("DELETE FROM notes WHERE day = ?1")?
            .execute([&day.raw])?;
        return Ok(None);
    }
    // Read back rather than `RETURNING`, which returns nothing when the content is unchanged.
    db.prepare_cached(
        "INSERT INTO notes (day, content, created_at, updated_at)
         VALUES (:day, :content, :now, :now)
         ON CONFLICT (day) DO UPDATE
             SET content = excluded.content,
                 updated_at = excluded.updated_at
             WHERE notes.content <> excluded.content",
    )?
    .execute(named_params! {
        ":day": day.raw,
        ":content": content,
        ":now": now,
    })?;
    query_note(db, day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        database::{open_test_database, WORKSPACE},
        models::core::{Day, Note},
    };

    const NOW: i64 = 1_791_000_000;

    fn day(raw: &str) -> Day {
        raw.to_string().try_into().unwrap()
    }

    fn save(db: &Connection, day_raw: &str, content: &str, now: i64) -> Option<Note> {
        save_note_row(db, &day(day_raw), content, now).unwrap()
    }

    fn get(db: &Connection, day_raw: &str) -> Option<Note> {
        query_note(db, &day(day_raw)).unwrap()
    }

    fn notes_count(db: &Connection) -> i64 {
        db.query_row("SELECT COUNT(*) FROM notes", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn a_day_has_no_note_until_one_is_saved() {
        let db = open_test_database(&WORKSPACE);
        assert!(get(&db, "2026-10-10").is_none());

        let saved = save(&db, "2026-10-10", "# Saturday", NOW).unwrap();
        assert_eq!(saved.day, day("2026-10-10"));
        assert_eq!(saved.content, "# Saturday");
        assert_eq!(saved.created_at.as_second(), NOW);
        assert_eq!(saved.updated_at.as_second(), NOW);
        assert_eq!(get(&db, "2026-10-10").unwrap().content, "# Saturday");
    }

    #[test]
    fn save_note_updates_the_content_and_keeps_created_at() {
        let db = open_test_database(&WORKSPACE);
        save(&db, "2026-10-10", "Before", NOW);
        let saved = save(&db, "2026-10-10", "After", NOW + 60).unwrap();
        assert_eq!(saved.content, "After");
        assert_eq!(saved.created_at.as_second(), NOW);
        assert_eq!(saved.updated_at.as_second(), NOW + 60);
        assert_eq!(notes_count(&db), 1);
    }

    #[test]
    fn save_note_keeps_updated_at_when_the_content_is_unchanged() {
        let db = open_test_database(&WORKSPACE);
        save(&db, "2026-10-10", "Same", NOW);
        let saved = save(&db, "2026-10-10", "Same", NOW + 60).unwrap();
        assert_eq!(saved.content, "Same");
        assert_eq!(saved.updated_at.as_second(), NOW);
    }

    #[test]
    fn save_note_keeps_the_content_as_typed() {
        let db = open_test_database(&WORKSPACE);
        let content = "  - [ ] Indented task\n\nTrailing line\n\n";
        assert_eq!(
            save(&db, "2026-10-10", content, NOW).unwrap().content,
            content
        );
    }

    #[test]
    fn save_note_deletes_the_note_when_blank() {
        let db = open_test_database(&WORKSPACE);
        save(&db, "2026-10-10", "# Saturday", NOW);
        assert!(save(&db, "2026-10-10", " \n\t\n", NOW + 60).is_none());
        assert!(get(&db, "2026-10-10").is_none());
        assert_eq!(notes_count(&db), 0);

        // Without a note to delete.
        assert!(save(&db, "2026-10-11", "", NOW).is_none());
        assert_eq!(notes_count(&db), 0);

        // Written again: a new note.
        let saved = save(&db, "2026-10-10", "Again", NOW + 120).unwrap();
        assert_eq!(saved.created_at.as_second(), NOW + 120);
    }

    #[test]
    fn notes_are_kept_per_day() {
        let db = open_test_database(&WORKSPACE);
        save(&db, "2026-10-09", "Friday", NOW);
        save(&db, "2026-10-10", "Saturday", NOW);
        save(&db, "2026-10-10", "", NOW + 60);
        assert_eq!(get(&db, "2026-10-09").unwrap().content, "Friday");
        assert!(get(&db, "2026-10-10").is_none());
    }

    #[test]
    fn list_notes_between_lists_the_days_notes_in_order() {
        let db = open_test_database(&WORKSPACE);
        for (day_raw, content) in [
            ("2026-10-31", "Last"),
            ("2026-09-30", "Before"),
            ("2026-10-01", "First"),
            ("2026-11-01", "After"),
            ("2026-10-15", "Middle"),
        ] {
            save(&db, day_raw, content, NOW);
        }
        let notes = query_notes_between(&db, &day("2026-10-01"), &day("2026-10-31")).unwrap();
        let contents: Vec<&str> = notes.iter().map(|note| note.content.as_str()).collect();
        assert_eq!(contents, ["First", "Middle", "Last"]);
        assert!(
            query_notes_between(&db, &day("2026-12-01"), &day("2026-12-31"))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn list_note_months_lists_each_month_once_most_recent_first() {
        let db = open_test_database(&WORKSPACE);
        assert!(query_note_months(&db, None).unwrap().is_empty());
        for day_raw in ["2026-09-30", "2026-10-01", "2026-10-15", "2025-12-31"] {
            save(&db, day_raw, "Note", NOW);
        }
        assert_eq!(
            query_note_months(&db, None).unwrap(),
            ["2026-10", "2026-09", "2025-12"]
        );
    }

    #[test]
    fn a_note_is_private_until_it_is_shared() {
        let db = open_test_database(&WORKSPACE);
        let share = |shared| set_shared(&db, &day("2026-10-10"), shared).unwrap();
        assert!(share(true).is_none(), "Without a note to share");
        assert!(!save(&db, "2026-10-10", "Before", NOW).unwrap().shared);
        let shared = share(true).unwrap();
        assert!(shared.shared);
        assert_eq!(shared.updated_at.as_second(), NOW);

        // Editing it changes nothing to it, unlike writing a new one
        assert!(save(&db, "2026-10-10", "After", NOW + 60).unwrap().shared);
        assert!(!share(false).unwrap().shared);
        share(true);
        save(&db, "2026-10-10", "", NOW + 60);
        assert!(!save(&db, "2026-10-10", "New", NOW + 60).unwrap().shared);
    }

    #[test]
    fn the_notes_of_teammates_are_listed_by_day_then_by_author() {
        let db = open_test_database(&WORKSPACE);
        let user: Login = "octocat".try_into().unwrap();
        for (author, day_raw) in [
            ("mona", "2026-10-02"),
            ("hubot", "2026-10-02"),
            ("mona", "2026-10-01"),
            ("mona", "2026-09-30"),
            // From when it was the account of a teammate
            ("octocat", "2026-10-01"),
            ("octocat", "2026-08-01"),
        ] {
            db.execute(
                "INSERT INTO team_notes (author, day, content, created_at, updated_at) VALUES (?1, ?2, 'Text', 0, 0)",
                [author, day_raw],
            )
            .unwrap();
        }
        let (start, end) = (day("2026-10-01"), day("2026-10-31"));
        let notes = query_team_notes_between(&db, &user, &start, &end).unwrap();
        let found: Vec<_> = notes
            .iter()
            .map(|note| (note.day.raw.as_str(), note.author.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                ("2026-10-01", "mona"),
                ("2026-10-02", "hubot"),
                ("2026-10-02", "mona")
            ]
        );
        assert_eq!(
            query_note_months(&db, Some(&user)).unwrap(),
            ["2026-10", "2026-09"]
        );
        assert!(query_note_months(&db, None).unwrap().is_empty());
    }

    #[test]
    fn the_database_rejects_empty_notes() {
        let db = open_test_database(&WORKSPACE);
        assert!(db
            .execute(
                "INSERT INTO notes (day, content, created_at, updated_at) VALUES ('2026-10-10', '', 0, 0)",
                [],
            )
            .is_err());
    }

    #[test]
    fn note_serializes_with_its_day_and_timestamps() {
        let db = open_test_database(&WORKSPACE);
        let note = save(&db, "2026-10-10", "# Saturday", NOW).unwrap();
        assert_eq!(
            serde_json::to_value(note).unwrap(),
            serde_json::json!({
                "day": "2026-10-10",
                "content": "# Saturday",
                "shared": false,
                "createdAt": "2026-10-03T04:00:00Z",
                "updatedAt": "2026-10-03T04:00:00Z",
            })
        );
    }
}
