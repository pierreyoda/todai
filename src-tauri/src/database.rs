use rusqlite::{
    backup::{Backup, StepResult},
    Connection, ErrorCode, OpenFlags,
};
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

use crate::errors::{Result, TodaiError};

pub mod models;

/// A kind of todai database, with its own migrations.
pub struct DatabaseKind {
    name: &'static str,
    /// Stored in `PRAGMA application_id`, so that a database is never opened as another kind.
    ///
    /// Four ASCII letters, one per byte: "TD" for todai, then the kind.
    application_id: i32,
    /// The one of the databases of this kind made before its schema started over, if it did: they're recognized, but
    /// can't be migrated.
    previous_application_id: Option<i32>,
    migrations: &'static [Migration],
}

/// One step of a schema, from a folder of `migrations/` or `migrations-app/`.
struct Migration {
    up: &'static str,
    /// Removes what `up` adds.
    down: &'static str,
}

/// The migration of the folder `$folder`, relative to this file's.
macro_rules! migration {
    ($folder:literal) => {
        Migration {
            up: include_str!(concat!($folder, "/up.sql")),
            down: include_str!(concat!($folder, "/down.sql")),
        }
    };
}

/// A workspace's tickets (with their links), sprints, chantiers, tags and notes, and what it last synchronized.
pub const WORKSPACE: DatabaseKind = DatabaseKind {
    name: "workspace",
    // "TDW2" (ToDai Workspace, 2nd schema).
    application_id: 0x5444_5732,
    // "TDWS" (ToDai WorkSpace), whose schema went up to version 13.
    previous_application_id: Some(0x5444_5753),
    migrations: &[
        migration!("../migrations/2026-10-01-01-init"),
        migration!("../migrations/2026-12-22-01-sync_state"),
        migration!("../migrations/2026-12-22-02-notion_chantiers"),
        migration!("../migrations/2026-12-22-03-notion_checks"),
        migration!("../migrations/2026-12-22-04-matching_tickets"),
        migration!("../migrations/2026-12-22-05-synced_tickets"),
        migration!("../migrations/2026-12-22-06-notion_pull_requests"),
        migration!("../migrations/2026-12-22-07-notion_sprints"),
        migration!("../migrations/2026-12-22-08-ticket_statuses"),
        migration!("../migrations/2026-12-22-09-sprint_tickets"),
        migration!("../migrations/2026-12-22-10-unlinked_chantiers"),
        migration!("../migrations/2026-12-23-01-dismissed_chantiers"),
        migration!("../migrations/2026-12-23-02-team_recap"),
        migration!("../migrations/2026-12-23-03-sprint_teams"),
        migration!("../migrations/2026-12-23-04-almost_done_statuses"),
        migration!("../migrations/2026-12-24-01-bulk_edit"),
        migration!("../migrations/2026-12-25-01-cancelled_statuses"),
        migration!("../migrations/2026-12-26-01-status_dates"),
        migration!("../migrations/2026-12-26-02-scope_history"),
        migration!("../migrations/2026-12-27-01-search_only_new_text"),
    ],
};

/// The workspaces, shared by the whole app.
pub const APP: DatabaseKind = DatabaseKind {
    name: "app",
    // "TDAP" (ToDai APp).
    application_id: 0x5444_4150,
    previous_application_id: None,
    migrations: &[
        migration!("../migrations-app/2026-10-07-01-init"),
        migration!("../migrations-app/2026-10-10-01-workspace_backups"),
        migration!("../migrations-app/2026-10-10-02-workspace_github"),
        migration!("../migrations-app/2026-10-11-01-workspace_links"),
        migration!("../migrations-app/2026-10-16-01-workspace_notion"),
        migration!("../migrations-app/2026-12-22-01-sync_backups"),
        migration!("../migrations-app/2026-12-22-02-team_links"),
    ],
};

/// Opens (or creates) the `kind` database at `path`, and migrates it.
///
/// Fails without writing to it if it's not a `kind` database, comes from a newer version of todai, or has the previous
/// schema ([`TodaiError::PreviousSchema`]).
pub fn open(path: impl AsRef<Path>, kind: &DatabaseKind) -> Result<Connection> {
    let path = path.as_ref();
    check_before_writing(path, kind, true)?;
    let conn = Connection::open(path)?;
    check_kind(&conn, path, kind, true)?;
    init(conn, kind)
}

/// Opens the existing `kind` database at `path`, and migrates it if it comes from an older version of todai.
///
/// Unlike [`open`], fails without writing to it if it's blank (an empty file, or SQLite without any table), and
/// without creating it if it's missing.
pub fn open_existing(path: impl AsRef<Path>, kind: &DatabaseKind) -> Result<Connection> {
    let path = path.as_ref();
    check_before_writing(path, kind, false)?;
    let flags = OpenFlags::default().difference(OpenFlags::SQLITE_OPEN_CREATE);
    let conn = Connection::open_with_flags(path, flags)?;
    check_kind(&conn, path, kind, false)?;
    init(conn, kind)
}

/// Opens the existing `kind` database at `path` read-only: neither created, migrated nor otherwise written to, e.g. to
/// copy it.
///
/// Fails if it's not a `kind` database (blank ones included), comes from a newer version of todai, or has the previous
/// schema ([`TodaiError::PreviousSchema`]).
pub fn open_read_only(path: impl AsRef<Path>, kind: &DatabaseKind) -> Result<Connection> {
    let path = path.as_ref();
    let conn = connect_read_only(path)?;
    check_kind(&conn, path, kind, false)?;
    Ok(conn)
}

fn connect_read_only(path: &Path) -> rusqlite::Result<Connection> {
    Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
}

/// Checks the database at `path`, if there is one, with a read-only connection: merely closing a read-write one can
/// write to the file, as it moves the content of its `-wal` file (e.g. left by a crash) into it.
///
/// Only fails if it's refused. If it can't be read that way (e.g. a crash left a change to undo first), opening it
/// read-write either recovers it or tells why.
fn check_before_writing(path: &Path, kind: &DatabaseKind, allow_blank: bool) -> Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let checked = connect_read_only(path)
        .map_err(TodaiError::from)
        .and_then(|conn| check_kind(&conn, path, kind, allow_blank));
    match checked {
        Err(refused @ (TodaiError::InvalidDatabase(_) | TodaiError::PreviousSchema(_))) => {
            Err(refused)
        }
        _ => Ok(()),
    }
}

/// Whether the file at `path` is a `kind` database with the previous schema, to tell in a list, e.g. of backups.
///
/// Reads its header rather than opening it, which is faster and leaves no file next to it: not to be used on a database
/// that's open, as closing the file would release SQLite's locks on it. `false` if the file can't be read, or if its
/// kind is still in its `-wal` file: opening it tells.
pub fn has_previous_schema(path: impl AsRef<Path>, kind: &DatabaseKind) -> bool {
    // See https://www.sqlite.org/fileformat.html#the_database_header
    const MAGIC: &[u8] = b"SQLite format 3\0";
    const APPLICATION_ID: std::ops::Range<usize> = 68..72;
    let mut header = [0; APPLICATION_ID.end];
    let read = fs::File::open(path).and_then(|mut file| file.read_exact(&mut header));
    read.is_ok()
        && header.starts_with(MAGIC)
        && kind
            .previous_application_id
            .is_some_and(|id| header[APPLICATION_ID] == id.to_be_bytes())
}

/// Whether `conn`'s `kind` database comes from an older version of todai: opening it read-write migrates it.
pub fn needs_migration(conn: &Connection, kind: &DatabaseKind) -> Result<bool> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    Ok(version < kind.migrations.len() as i64)
}

/// Writes a copy of `conn`'s database to `to`: consistent even while it's in use, compacted, and self-contained (in
/// rollback journal mode rather than WAL, so without `-wal` and `-shm` files next to it). Its kind and version are
/// kept: it can be opened like the original.
///
/// Written next to `to`, then renamed: `to` is never a partial copy, and is replaced if it exists. `conn` can be
/// read-only, but not within a transaction.
pub fn snapshot(conn: &Connection, to: &Path) -> Result<()> {
    let mut partial = to.as_os_str().to_owned();
    partial.push(".partial");
    let partial = PathBuf::from(partial);
    let partial_db = partial
        .to_str()
        .ok_or_else(|| TodaiError::InvalidPath(format!("{} is not valid UTF-8", to.display())))?;
    // `VACUUM INTO` needs a new file: an interrupted snapshot may have left one.
    remove_file_if_exists(&partial)?;

    let written = (|| -> Result<()> {
        conn.execute("VACUUM INTO ?1", [partial_db])?;
        // Closed right away, before the rename.
        Connection::open_with_flags(
            &partial,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?
        .pragma_update(None, "journal_mode", "DELETE")?;
        fs::rename(&partial, to)?;
        Ok(())
    })();
    if written.is_err() {
        // Best effort: the error worth reporting is the snapshot's.
        let _ = fs::remove_file(&partial);
    }
    written
}

/// Replaces the content of `conn`'s `kind` database with the one of the `kind` database at `from`, left untouched,
/// then migrates it if it comes from an older version of todai. `conn` stays open, and usable afterwards.
///
/// Fails without changing `conn`'s database if `from` is not a `kind` database (blank ones included), or comes from a
/// newer version.
pub fn restore(conn: &mut Connection, from: &Path, kind: &DatabaseKind) -> Result<()> {
    let source = open_read_only(from, kind)?;
    // In WAL mode, a database can only be overwritten by one of the same page size: the rollback journal takes any.
    conn.pragma_update(None, "journal_mode", "DELETE")?;
    let copied = copy_all(&source, conn, from);
    // Back to WAL, whether copied or not: a failed copy leaves the database unchanged.
    configure_and_migrate(conn, kind)?;
    copied?;
    // Its statements were prepared against the previous schema.
    conn.flush_prepared_statement_cache();
    Ok(())
}

/// Copies `source`'s database, read from `path`, over `destination`'s, in a single step.
fn copy_all(source: &Connection, destination: &mut Connection, path: &Path) -> Result<()> {
    match Backup::new(source, destination)?.step(-1)? {
        StepResult::Done => Ok(()),
        // Busy or locked: another connection holds either database, which the app never does.
        step => Err(TodaiError::InvalidDatabase(format!(
            "could not copy {}: {step:?}",
            path.display()
        ))),
    }
}

/// Configures `conn`, checked to be a `kind` database, and migrates it.
fn init(mut conn: Connection, kind: &DatabaseKind) -> Result<Connection> {
    configure_and_migrate(&mut conn, kind)?;
    Ok(conn)
}

fn configure_and_migrate(conn: &mut Connection, kind: &DatabaseKind) -> Result<()> {
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    migrate(conn, kind)
}

/// Removes the file at `path`, if any.
pub(crate) fn remove_file_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}

/// An in-memory `kind` database, migrated.
#[cfg(test)]
pub fn open_test_database(kind: &DatabaseKind) -> Connection {
    open(":memory:", kind).unwrap()
}

/// A `kind` database at `path`, still without any of its migrations: to be migrated. Closed once created.
#[cfg(test)]
pub fn create_outdated_test_database(path: &Path, kind: &DatabaseKind) {
    Connection::open(path)
        .unwrap()
        .pragma_update(None, "application_id", kind.application_id)
        .unwrap();
}

/// A workspace database at `path` with the previous schema (only what tests need of it), in WAL mode as todai leaves
/// it. Returned open, e.g. to keep its `-wal` file.
#[cfg(test)]
pub fn create_previous_test_workspace(path: &Path) -> Connection {
    let conn = Connection::open(path).unwrap();
    conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    conn.execute_batch(
        "CREATE TABLE todos (id TEXT PRIMARY KEY, day TEXT NOT NULL, title TEXT NOT NULL);
         INSERT INTO todos (id, day, title) VALUES ('t', '2026-10-10', 'Previous');",
    )
    .unwrap();
    conn.pragma_update(None, "user_version", 13).unwrap();
    conn.pragma_update(
        None,
        "application_id",
        WORKSPACE.previous_application_id.unwrap(),
    )
    .unwrap();
    conn
}

/// Accepts a blank database if `allow_blank`, to be initialized as a `kind` one.
fn check_kind(
    conn: &Connection,
    path: &Path,
    kind: &DatabaseKind,
    allow_blank: bool,
) -> Result<()> {
    let invalid = || {
        TodaiError::InvalidDatabase(format!(
            "{} is not a todai {} database",
            path.display(),
            kind.name
        ))
    };
    let header = || -> rusqlite::Result<(i32, i64)> {
        Ok((
            conn.pragma_query_value(None, "application_id", |r| r.get(0))?,
            conn.pragma_query_value(None, "user_version", |r| r.get(0))?,
        ))
    };
    // Reading the header is the first access to the file.
    let (application_id, version) = match header() {
        Err(rusqlite::Error::SqliteFailure(error, _)) if error.code == ErrorCode::NotADatabase => {
            return Err(invalid())
        }
        header => header?,
    };

    let known = match application_id {
        id if id == kind.application_id => true,
        id if Some(id) == kind.previous_application_id => {
            return Err(TodaiError::PreviousSchema(path.display().to_string()))
        }
        // A new database, unless another application created tables in it.
        0 if version == 0 => {
            let blank = conn.query_row("SELECT COUNT(*) FROM sqlite_schema", [], |r| {
                r.get::<_, i64>(0)
            })? == 0;
            if blank && !allow_blank {
                return Err(TodaiError::InvalidDatabase(format!(
                    "{} is blank, not yet a todai {} database",
                    path.display(),
                    kind.name
                )));
            }
            blank
        }
        _ => false,
    };
    if !known {
        return Err(invalid());
    }
    if version > kind.migrations.len() as i64 {
        return Err(TodaiError::InvalidDatabase(format!(
            "{} comes from a newer version of todai",
            path.display()
        )));
    }
    Ok(())
}

fn migrate(conn: &mut Connection, kind: &DatabaseKind) -> Result<()> {
    let current: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    for (i, migration) in kind.migrations.iter().enumerate().skip(current as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(migration.up)?;
        tx.pragma_update(None, "user_version", (i + 1) as i64)?;
        tx.pragma_update(None, "application_id", kind.application_id)?;
        tx.commit()?;
    }
    Ok(())
}

/// Reverts the migrations of `conn`'s `kind` database, the latest first, until only `version` of them remain. For
/// development: the application never calls it.
pub fn migrate_down(conn: &mut Connection, kind: &DatabaseKind, version: usize) -> Result<()> {
    let current: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let applied = usize::try_from(current)
        .ok()
        .and_then(|current| kind.migrations.get(version..current))
        .ok_or_else(|| {
            TodaiError::InvalidDatabase(format!("can't go from version {current} to {version}"))
        })?;
    for (i, migration) in applied.iter().enumerate().rev() {
        let tx = conn.transaction()?;
        tx.execute_batch(migration.down)?;
        tx.pragma_update(
            None,
            "user_version",
            i64::try_from(version + i).unwrap_or(current),
        )?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(conn: &Connection) -> (i32, i64) {
        (
            conn.pragma_query_value(None, "application_id", |r| r.get(0))
                .unwrap(),
            conn.pragma_query_value(None, "user_version", |r| r.get(0))
                .unwrap(),
        )
    }

    const REVERSIBLE: DatabaseKind = DatabaseKind {
        name: "test",
        application_id: 1,
        previous_application_id: None,
        migrations: &[
            Migration {
                up: "CREATE TABLE a (id);",
                down: "DROP TABLE a;",
            },
            Migration {
                up: "CREATE TABLE b (id);",
                down: "DROP TABLE b;",
            },
        ],
    };

    /// `sql` without what SQLite can store differently for the same schema: comments, spaces and quotes of names.
    fn normalized(sql: &str) -> String {
        sql.lines()
            .map(|line| line.split_once("--").map_or(line, |(code, _)| code))
            .flat_map(str::chars)
            .filter(|c| !c.is_whitespace() && *c != '"')
            .collect()
    }

    /// The definitions of the tables, indexes, views and triggers.
    fn schema(conn: &Connection) -> Vec<String> {
        conn.prepare("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY name")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(|sql: rusqlite::Result<String>| normalized(&sql.unwrap()))
            .collect()
    }

    #[test]
    fn migrate_down_reverts_the_latest_migrations() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn, &REVERSIBLE).unwrap();
        migrate_down(&mut conn, &REVERSIBLE, 1).unwrap();
        assert_eq!(schema(&conn), [normalized("CREATE TABLE a (id)")]);
        assert_eq!(header(&conn), (1, 1));
    }

    #[test]
    fn migrate_down_rejects_a_version_that_it_cannot_reach() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn, &REVERSIBLE).unwrap();
        assert!(migrate_down(&mut conn, &REVERSIBLE, 3).is_err());
        assert_eq!(header(&conn), (1, 2));
    }

    #[test]
    fn each_down_restores_the_schema_before_its_up() {
        for kind in [&WORKSPACE, &APP] {
            let conn = Connection::open_in_memory().unwrap();
            conn.pragma_update(None, "foreign_keys", "ON").unwrap();
            for (i, migration) in kind.migrations.iter().enumerate() {
                let before = schema(&conn);
                conn.execute_batch(migration.up).unwrap();
                conn.execute_batch(migration.down).unwrap();
                assert_eq!(schema(&conn), before, "{} migration {}", kind.name, i + 1);
                conn.execute_batch(migration.up).unwrap();
            }
        }
    }

    #[test]
    fn migrate_down_reverts_all_the_migrations_one_after_the_other() {
        for kind in [&WORKSPACE, &APP] {
            let mut conn = Connection::open_in_memory().unwrap();
            conn.pragma_update(None, "foreign_keys", "ON").unwrap();
            migrate(&mut conn, kind).unwrap();
            let migrated = schema(&conn);
            migrate_down(&mut conn, kind, 0).unwrap();
            assert_eq!(schema(&conn), Vec::<String>::new(), "{}", kind.name);
            migrate(&mut conn, kind).unwrap();
            assert_eq!(schema(&conn), migrated, "{}", kind.name);
        }
    }

    #[test]
    fn down_of_the_sync_backups_keeps_the_other_backups() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "foreign_keys", "ON").unwrap();
        migrate(&mut conn, &APP).unwrap();
        conn.execute_batch(
            "INSERT INTO workspaces (id, name, path, created_at) VALUES ('w', 'W', '/w', 0);
             INSERT INTO workspace_backups (id, workspace_id, path, kind, created_at)
             VALUES ('1', 'w', '/1', 'manual', 0), ('2', 'w', '/2', 'pre_pull', 0);",
        )
        .unwrap();
        migrate_down(&mut conn, &APP, 5).unwrap();
        let kept: String = conn
            .query_row("SELECT group_concat(id) FROM workspace_backups", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(kept, "1");
    }

    #[test]
    fn migration_folders_are_listed_in_order() {
        for (kind, folder) in [(&WORKSPACE, "migrations"), (&APP, "migrations-app")] {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
            let mut names: Vec<String> = fs::read_dir(&dir)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            assert_eq!(names.len(), kind.migrations.len(), "{folder}");
            for (name, migration) in names.iter().zip(kind.migrations) {
                // `YYYY-MM-DD-NN-name`
                let prefix: String = name
                    .chars()
                    .take(14)
                    .map(|c| if c.is_ascii_digit() { '0' } else { c })
                    .collect();
                assert_eq!(prefix, "0000-00-00-00-", "{name}");
                let read = |file| fs::read_to_string(dir.join(name).join(file)).unwrap();
                assert_eq!(read("up.sql"), migration.up, "{name}");
                assert_eq!(read("down.sql"), migration.down, "{name}");
            }
        }
    }

    #[test]
    fn open_migrates_a_new_database_and_marks_its_kind() {
        for kind in [&WORKSPACE, &APP] {
            let conn = open_test_database(kind);
            assert_eq!(
                header(&conn),
                (kind.application_id, kind.migrations.len() as i64)
            );
        }
    }

    #[test]
    fn open_rejects_a_database_of_another_kind() {
        let dir = tempfile::tempdir().unwrap();
        let workspace = dir.path().join("workspace.sqlite3");
        let app = dir.path().join("app.sqlite3");
        open(&workspace, &WORKSPACE).unwrap();
        open(&app, &APP).unwrap();
        assert!(matches!(
            open(&workspace, &APP),
            Err(TodaiError::InvalidDatabase(_))
        ));
        assert!(matches!(
            open(&app, &WORKSPACE),
            Err(TodaiError::InvalidDatabase(_))
        ));
    }

    #[test]
    fn open_rejects_files_from_other_applications() {
        let dir = tempfile::tempdir().unwrap();

        let text = dir.path().join("notes.txt");
        std::fs::write(
            &text,
            "Not a database, but long enough to have a header.".repeat(10),
        )
        .unwrap();
        assert!(matches!(
            open(&text, &WORKSPACE),
            Err(TodaiError::InvalidDatabase(_))
        ));

        let other = dir.path().join("other.sqlite3");
        Connection::open(&other)
            .unwrap()
            .execute_batch("CREATE TABLE things (id INTEGER PRIMARY KEY)")
            .unwrap();
        assert!(matches!(
            open(&other, &WORKSPACE),
            Err(TodaiError::InvalidDatabase(_))
        ));
        // Unchanged.
        assert_eq!(header(&Connection::open(&other).unwrap()), (0, 0));
    }

    #[test]
    fn open_existing_rejects_blank_and_missing_files_without_creating_them() {
        let dir = tempfile::tempdir().unwrap();

        let empty = dir.path().join("empty.sqlite3");
        std::fs::write(&empty, "").unwrap();
        assert!(matches!(
            open_existing(&empty, &WORKSPACE),
            Err(TodaiError::InvalidDatabase(_))
        ));
        assert_eq!(std::fs::metadata(&empty).unwrap().len(), 0);

        let blank = dir.path().join("blank.sqlite3");
        // A valid SQLite file, without any table.
        Connection::open(&blank)
            .unwrap()
            .execute_batch("CREATE TABLE things (id INTEGER PRIMARY KEY); DROP TABLE things;")
            .unwrap();
        assert!(std::fs::metadata(&blank).unwrap().len() > 0);
        assert!(matches!(
            open_existing(&blank, &WORKSPACE),
            Err(TodaiError::InvalidDatabase(_))
        ));
        assert_eq!(header(&Connection::open(&blank).unwrap()), (0, 0));

        let missing = dir.path().join("missing.sqlite3");
        assert!(open_existing(&missing, &WORKSPACE).is_err());
        assert!(!missing.exists());
    }

    #[test]
    fn open_existing_rejects_other_kinds_and_applications() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("app.sqlite3");
        open(&app, &APP).unwrap();
        assert!(matches!(
            open_existing(&app, &WORKSPACE),
            Err(TodaiError::InvalidDatabase(_))
        ));

        let other = dir.path().join("other.sqlite3");
        Connection::open(&other)
            .unwrap()
            .execute_batch("CREATE TABLE things (id INTEGER PRIMARY KEY)")
            .unwrap();
        assert!(matches!(
            open_existing(&other, &WORKSPACE),
            Err(TodaiError::InvalidDatabase(_))
        ));
        assert_eq!(header(&Connection::open(&other).unwrap()), (0, 0));
    }

    #[test]
    fn open_existing_migrates_a_database_from_an_older_version() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("workspace.sqlite3");
        create_outdated_test_database(&path, &WORKSPACE);
        let conn = open_existing(&path, &WORKSPACE).unwrap();
        assert_eq!(
            header(&conn),
            (WORKSPACE.application_id, WORKSPACE.migrations.len() as i64)
        );
    }

    /// A workspace database at `path`, with a tag named `name`.
    fn workspace_with_tag(path: &Path, name: &str) -> Connection {
        let conn = open(path, &WORKSPACE).unwrap();
        conn.execute(
            "INSERT INTO tags (id, name, color, created_at, updated_at) VALUES (?1, ?1, 0, 0, 0)",
            [name],
        )
        .unwrap();
        conn
    }

    fn tag_names(conn: &Connection) -> Vec<String> {
        conn.prepare("SELECT name FROM tags ORDER BY name")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    fn journal_mode(conn: &Connection) -> String {
        conn.pragma_query_value(None, "journal_mode", |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn open_read_only_neither_creates_nor_migrates() {
        let dir = tempfile::tempdir().unwrap();

        let missing = dir.path().join("missing.sqlite3");
        assert!(open_read_only(&missing, &WORKSPACE).is_err());
        assert!(!missing.exists());

        let old = dir.path().join("old.sqlite3");
        create_outdated_test_database(&old, &WORKSPACE);
        let conn = open_read_only(&old, &WORKSPACE).unwrap();
        assert!(needs_migration(&conn, &WORKSPACE).unwrap());
        assert_eq!(header(&conn), (WORKSPACE.application_id, 0));
        assert!(conn
            .execute_batch("CREATE TABLE things (id INTEGER)")
            .is_err());

        let current = dir.path().join("current.sqlite3");
        open(&current, &WORKSPACE).unwrap();
        let conn = open_read_only(&current, &WORKSPACE).unwrap();
        assert!(!needs_migration(&conn, &WORKSPACE).unwrap());

        let app = dir.path().join("app.sqlite3");
        open(&app, &APP).unwrap();
        assert!(matches!(
            open_read_only(&app, &WORKSPACE),
            Err(TodaiError::InvalidDatabase(_))
        ));
    }

    #[test]
    fn snapshot_writes_a_self_contained_copy() {
        let dir = tempfile::tempdir().unwrap();
        let conn = workspace_with_tag(&dir.path().join("work.sqlite3"), "Work");
        assert_eq!(journal_mode(&conn), "wal");

        let copy = dir.path().join("copy.sqlite3");
        snapshot(&conn, &copy).unwrap();
        let copied = open_read_only(&copy, &WORKSPACE).unwrap();
        assert_eq!(
            header(&copied),
            (WORKSPACE.application_id, WORKSPACE.migrations.len() as i64)
        );
        assert_eq!(journal_mode(&copied), "delete");
        assert_eq!(tag_names(&copied), ["Work"]);
        drop(copied);
        for leftover in [
            "copy.sqlite3.partial",
            "copy.sqlite3-wal",
            "copy.sqlite3-shm",
        ] {
            assert!(!dir.path().join(leftover).exists(), "{leftover}");
        }
    }

    #[test]
    fn snapshot_replaces_existing_files_and_reads_closed_databases() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("work.sqlite3");
        // Closed, like the databases of the workspaces that aren't active.
        drop(workspace_with_tag(&path, "Work"));
        let copy = dir.path().join("copy.sqlite3");
        fs::write(&copy, "Previous export").unwrap();
        fs::write(dir.path().join("copy.sqlite3.partial"), "Interrupted").unwrap();

        snapshot(&open_read_only(&path, &WORKSPACE).unwrap(), &copy).unwrap();
        assert_eq!(
            tag_names(&open_read_only(&copy, &WORKSPACE).unwrap()),
            ["Work"]
        );
    }

    #[test]
    fn restore_replaces_the_content_in_place() {
        let dir = tempfile::tempdir().unwrap();
        let backup = dir.path().join("backup.sqlite3");
        snapshot(
            &workspace_with_tag(&dir.path().join("before.sqlite3"), "Before"),
            &backup,
        )
        .unwrap();
        let backup_bytes = fs::read(&backup).unwrap();

        let path = dir.path().join("work.sqlite3");
        let mut conn = workspace_with_tag(&path, "After");
        restore(&mut conn, &backup, &WORKSPACE).unwrap();
        assert_eq!(tag_names(&conn), ["Before"]);
        assert_eq!(journal_mode(&conn), "wal");
        assert!(conn
            .pragma_query_value(None, "foreign_keys", |r| r.get::<_, bool>(0))
            .unwrap());

        // Still usable, and persisted.
        conn.execute(
            "INSERT INTO tags (id, name, color, created_at, updated_at) VALUES ('later', 'Later', 0, 0, 0)",
            [],
        )
        .unwrap();
        drop(conn);
        assert_eq!(
            tag_names(&open_existing(&path, &WORKSPACE).unwrap()),
            ["Before", "Later"]
        );
        assert_eq!(fs::read(&backup).unwrap(), backup_bytes);
    }

    #[test]
    fn restore_migrates_a_backup_from_an_older_version() {
        let dir = tempfile::tempdir().unwrap();
        let backup = dir.path().join("backup.sqlite3");
        create_outdated_test_database(&backup, &WORKSPACE);

        let mut conn = workspace_with_tag(&dir.path().join("work.sqlite3"), "Work");
        restore(&mut conn, &backup, &WORKSPACE).unwrap();
        assert_eq!(
            header(&conn),
            (WORKSPACE.application_id, WORKSPACE.migrations.len() as i64)
        );
        // Created by a later migration.
        assert!(tag_names(&conn).is_empty());
        // The backup itself is left at its version.
        assert_eq!(header(&open_read_only(&backup, &WORKSPACE).unwrap()).1, 0);
    }

    #[test]
    fn restore_accepts_another_page_size() {
        let dir = tempfile::tempdir().unwrap();
        let backup = dir.path().join("backup.sqlite3");
        {
            let conn = Connection::open(&backup).unwrap();
            conn.pragma_update(None, "page_size", 8192).unwrap();
            let conn = init(conn, &WORKSPACE).unwrap();
            conn.execute(
                "INSERT INTO tags (id, name, color, created_at, updated_at) VALUES ('b', 'Backup', 0, 0, 0)",
                [],
            )
            .unwrap();
            assert_eq!(
                conn.pragma_query_value(None, "page_size", |r| r.get::<_, i64>(0))
                    .unwrap(),
                8192
            );
        }

        let mut conn = workspace_with_tag(&dir.path().join("work.sqlite3"), "Work");
        restore(&mut conn, &backup, &WORKSPACE).unwrap();
        assert_eq!(tag_names(&conn), ["Backup"]);
        assert_eq!(journal_mode(&conn), "wal");
    }

    #[test]
    fn restore_refuses_other_databases_without_changes() {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = workspace_with_tag(&dir.path().join("work.sqlite3"), "Work");

        let app = dir.path().join("app.sqlite3");
        open(&app, &APP).unwrap();
        let newer = dir.path().join("newer.sqlite3");
        open(&newer, &WORKSPACE)
            .unwrap()
            .pragma_update(None, "user_version", WORKSPACE.migrations.len() as i64 + 1)
            .unwrap();
        let missing = dir.path().join("missing.sqlite3");
        for path in [&app, &newer, &missing] {
            assert!(restore(&mut conn, path, &WORKSPACE).is_err(), "{path:?}");
        }
        assert!(!missing.exists());
        assert_eq!(tag_names(&conn), ["Work"]);
        assert_eq!(journal_mode(&conn), "wal");
    }

    #[test]
    fn open_adds_backups_to_an_existing_app_database() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.sqlite3");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(APP.migrations[0].up).unwrap();
            conn.pragma_update(None, "user_version", 1).unwrap();
            conn.pragma_update(None, "application_id", APP.application_id)
                .unwrap();
            conn.execute(
                "INSERT INTO workspaces (id, name, path, created_at) VALUES ('w', 'Work', '/work.sqlite3', 0)",
                [],
            )
            .unwrap();
        }

        let conn = open(&path, &APP).unwrap();
        let (auto_backup, auto_backup_keep): (bool, u32) = conn
            .query_row(
                "SELECT auto_backup, auto_backup_keep FROM workspaces WHERE id = 'w'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert!(auto_backup);
        assert_eq!(auto_backup_keep, 7);
        let backups: i64 = conn
            .query_row("SELECT COUNT(*) FROM workspace_backups", [], |r| r.get(0))
            .unwrap();
        assert_eq!(backups, 0);
    }

    #[test]
    fn open_leaves_existing_workspaces_unconnected_to_github() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.sqlite3");
        {
            // As left by the last version without GitHub.
            let conn = Connection::open(&path).unwrap();
            for migration in &APP.migrations[..2] {
                conn.execute_batch(migration.up).unwrap();
            }
            conn.pragma_update(None, "user_version", 2).unwrap();
            conn.pragma_update(None, "application_id", APP.application_id)
                .unwrap();
            conn.execute(
                "INSERT INTO workspaces (id, name, path, created_at) VALUES ('w', 'Work', '/work.sqlite3', 0)",
                [],
            )
            .unwrap();
        }

        let conn = open(&path, &APP).unwrap();
        assert_eq!(header(&conn).1, APP.migrations.len() as i64);
        let login: Option<String> = conn
            .query_row(
                "SELECT github_login FROM workspaces WHERE id = 'w'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(login, None);
        // A login is never empty: disconnecting sets it back to NULL.
        assert!(conn
            .execute("UPDATE workspaces SET github_login = '' WHERE id = 'w'", [])
            .is_err());
    }

    #[test]
    fn open_reads_the_synced_tickets_again_for_their_dates() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("work.sqlite3");
        let page = "0".repeat(32);
        {
            // As left by the last version without the dates.
            let conn = Connection::open(&path).unwrap();
            for migration in &WORKSPACE.migrations[..17] {
                conn.execute_batch(migration.up).unwrap();
            }
            conn.pragma_update(None, "user_version", 17).unwrap();
            conn.pragma_update(None, "application_id", WORKSPACE.application_id)
                .unwrap();
            for checks in ["chantier_ticket_checks", "sprint_ticket_checks"] {
                conn.execute(
                    &format!("INSERT INTO {checks} (page_id, checked_at, fully_checked_at) VALUES (?1, 5, 5)"),
                    [&page],
                )
                .unwrap();
            }
        }
        let conn = open(&path, &WORKSPACE).unwrap();
        for checks in ["chantier_ticket_checks", "sprint_ticket_checks"] {
            let sql = format!("SELECT checked_at, fully_checked_at FROM {checks}");
            let checked: (i64, Option<i64>) = conn
                .query_row(&sql, [], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap();
            assert_eq!(checked, (5, None));
        }
    }

    #[test]
    fn open_starts_the_record_of_the_scopes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("work.sqlite3");
        let page = "0".repeat(32);
        {
            // As left by the last version without the record.
            let conn = Connection::open(&path).unwrap();
            for migration in &WORKSPACE.migrations[..18] {
                conn.execute_batch(migration.up).unwrap();
            }
            conn.pragma_update(None, "user_version", 18).unwrap();
            conn.pragma_update(None, "application_id", WORKSPACE.application_id)
                .unwrap();
            conn.execute_batch(&format!(
                "INSERT INTO sprints (id, name, start_day, end_day, notion_page_id, sync_tickets, created_at, updated_at)
                 VALUES
                     ('read', 'Read', '2026-12-01', '2026-12-14', '{page}', 1, 0, 0),
                     ('regular', 'Regular', '2026-12-15', '2026-12-28', NULL, 0, 0, 0);
                 INSERT INTO sprint_ticket_checks (page_id, checked_at) VALUES ('{page}', 5);
                 INSERT INTO chantiers (id, name, color, created_at, updated_at)
                 VALUES ('c', 'Chantier', 0, 0, 0);
                 INSERT INTO tickets (id, title, sprint_id, chantier_id, position, created_at, updated_at, deleted_at)
                 VALUES
                     ('both', 'T', 'read', 'c', '80', 0, 7, NULL),
                     ('none', 'T', NULL, NULL, '80', 0, 7, NULL),
                     ('deleted', 'T', 'read', 'c', '80', 0, 7, 7);",
            ))
            .unwrap();
        }
        let conn = open(&path, &WORKSPACE).unwrap();
        let stays: String = conn
            .query_row(
                "SELECT group_concat(concat_ws(' ', ticket_id, kind, group_id, joined_at, left_at)) FROM ticket_stays",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(stays, "both sprint read,both chantier c");
        let records: String = conn
            .query_row(
                "SELECT group_concat(concat_ws(' ', kind, group_id, is_read, started_at > 1700000000)) FROM scope_records",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(records, "chantier c 0 1,sprint read 1 1,sprint regular 0 1");
    }

    #[test]
    fn open_turns_the_links_behaviors_on_for_existing_workspaces() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.sqlite3");
        {
            // As left by the last version without them.
            let conn = Connection::open(&path).unwrap();
            for migration in &APP.migrations[..3] {
                conn.execute_batch(migration.up).unwrap();
            }
            conn.pragma_update(None, "user_version", 3).unwrap();
            conn.pragma_update(None, "application_id", APP.application_id)
                .unwrap();
            conn.execute(
                "INSERT INTO workspaces (id, name, path, created_at) VALUES ('w', 'Work', '/work.sqlite3', 0)",
                [],
            )
            .unwrap();
        }

        let conn = open(&path, &APP).unwrap();
        assert_eq!(header(&conn).1, APP.migrations.len() as i64);
        let behaviors: (bool, bool, bool) = conn
            .query_row(
                "SELECT links_auto_refresh, links_suggest_done, links_paste_to_create FROM workspaces WHERE id = 'w'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(behaviors, (true, true, true));
        assert!(conn
            .execute("UPDATE workspaces SET links_suggest_done = 2", [])
            .is_err());
    }

    #[test]
    fn open_rejects_a_database_from_a_newer_version() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("workspace.sqlite3");
        open(&path, &WORKSPACE)
            .unwrap()
            .pragma_update(None, "user_version", WORKSPACE.migrations.len() as i64 + 1)
            .unwrap();
        assert!(matches!(
            open(&path, &WORKSPACE),
            Err(TodaiError::InvalidDatabase(_))
        ));
    }

    /// Copies the previous workspace open at `from` to `to` as a crash would leave it: with changes that are only in its
    /// `-wal` file, here all of them.
    fn crashed_previous_workspace(dir: &Path) -> PathBuf {
        let from = dir.join("running.sqlite3");
        let to = dir.join("crashed.sqlite3");
        let _running = create_previous_test_workspace(&from);
        for suffix in ["", "-wal"] {
            fs::copy(with_suffix(&from, suffix), with_suffix(&to, suffix)).unwrap();
        }
        to
    }

    fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
        let mut path = path.as_os_str().to_owned();
        path.push(suffix);
        path.into()
    }

    #[test]
    fn a_previous_workspace_is_refused_and_keeps_the_same_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let closed = dir.path().join("closed.sqlite3");
        drop(create_previous_test_workspace(&closed));
        assert!(!with_suffix(&closed, "-wal").exists());
        let crashed = crashed_previous_workspace(dir.path());
        assert!(fs::metadata(with_suffix(&crashed, "-wal")).unwrap().len() > 0);
        let mut current = workspace_with_tag(&dir.path().join("current.sqlite3"), "Work");

        for path in [&closed, &crashed] {
            let bytes = || {
                ["", "-wal"].map(|suffix| fs::read(with_suffix(path, suffix)).unwrap_or_default())
            };
            let before = bytes();
            for (refusal, attempt) in [
                (open(path, &WORKSPACE).err(), "open"),
                (open_existing(path, &WORKSPACE).err(), "open_existing"),
                (open_read_only(path, &WORKSPACE).err(), "open_read_only"),
                (restore(&mut current, path, &WORKSPACE).err(), "restore"),
            ] {
                assert!(
                    matches!(refusal, Some(TodaiError::PreviousSchema(_))),
                    "{attempt} {path:?}: {refusal:?}"
                );
                assert!(bytes() == before, "{attempt} changed {path:?}");
            }
        }
        // Nor is what a backup would have replaced.
        assert_eq!(tag_names(&current), ["Work"]);
        // Still readable by the previous version, with what was in its `-wal` file.
        let title: String = Connection::open(&crashed)
            .unwrap()
            .query_row("SELECT title FROM todos", [], |r| r.get(0))
            .unwrap();
        assert_eq!(title, "Previous");
    }

    #[test]
    fn has_previous_schema_only_recognizes_previous_workspaces() {
        let dir = tempfile::tempdir().unwrap();
        let path = |name: &str| dir.path().join(name);
        drop(create_previous_test_workspace(&path("previous")));
        assert!(has_previous_schema(path("previous"), &WORKSPACE));
        assert!(!has_previous_schema(path("previous"), &APP));

        open(path("current"), &WORKSPACE).unwrap();
        open(path("app"), &APP).unwrap();
        fs::write(path("empty"), "").unwrap();
        fs::write(path("text"), "TDWS ".repeat(100)).unwrap();
        for other in ["current", "app", "empty", "text", "missing"] {
            assert!(!has_previous_schema(path(other), &WORKSPACE), "{other}");
        }
    }

    #[test]
    fn the_backups_are_kept_when_their_kinds_change() {
        let mut conn = Connection::open_in_memory().unwrap();
        let before = DatabaseKind {
            migrations: &APP.migrations[..5],
            ..APP
        };
        configure_and_migrate(&mut conn, &before).unwrap();
        conn.execute_batch(
            "INSERT INTO workspaces (id, name, path, created_at) VALUES ('w', 'Work', '/w', 0);
             INSERT INTO workspace_backups (id, workspace_id, path, kind, created_at)
             VALUES ('a', 'w', '/a', 'manual', 1), ('b', 'w', '/b', 'pre_restore', 2);",
        )
        .unwrap();
        configure_and_migrate(&mut conn, &APP).unwrap();

        let backups = |conn: &Connection| -> Vec<(String, String, String, String, i64)> {
            conn.prepare("SELECT id, workspace_id, path, kind, created_at FROM workspace_backups ORDER BY id")
                .unwrap()
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        };
        let row =
            |id: &str, kind: &str, at| (id.into(), "w".into(), format!("/{id}"), kind.into(), at);
        assert_eq!(
            backups(&conn),
            [row("a", "manual", 1), row("b", "pre_restore", 2)]
        );

        let insert = "INSERT INTO workspace_backups (id, workspace_id, path, kind, created_at)
                      VALUES (?1, 'w', ?1, ?1, 3)";
        for kind in ["pre_pull", "pre_discard"] {
            conn.execute(insert, [kind]).unwrap();
        }
        assert!(conn.execute(insert, ["other"]).is_err());
        // Still go with their workspace
        conn.execute("DELETE FROM workspaces", []).unwrap();
        assert_eq!(backups(&conn), []);
    }

    #[test]
    fn a_workspace_keeps_its_chantiers_without_notion() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("workspace.sqlite3");
        create_outdated_test_database(&path, &WORKSPACE);
        {
            let conn = Connection::open(&path).unwrap();
            for migration in &WORKSPACE.migrations[..2] {
                conn.execute_batch(migration.up).unwrap();
            }
            conn.execute_batch(
                "INSERT INTO chantiers (id, name, color, created_at, updated_at) VALUES ('c', 'Export', 0, 0, 0);",
            )
            .unwrap();
            conn.pragma_update(None, "user_version", 2).unwrap();
        }
        let conn = open_existing(&path, &WORKSPACE).unwrap();
        let chantier: (String, Option<String>) = conn
            .query_row("SELECT name, notion_page_id FROM chantiers", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!(chantier, ("Export".into(), None));
    }

    #[test]
    fn a_workspace_keeps_its_tickets_as_they_are() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("workspace.sqlite3");
        create_outdated_test_database(&path, &WORKSPACE);
        {
            let conn = Connection::open(&path).unwrap();
            for migration in &WORKSPACE.migrations[..5] {
                conn.execute_batch(migration.up).unwrap();
            }
            conn.execute_batch(
                "INSERT INTO chantiers (id, name, notion_page_id, color, created_at, updated_at)
                 VALUES ('c', 'Export', '0b7c1f7a2f0e4a579d6c3f1f0c5a9e22', 0, 0, 0);
                 INSERT INTO tickets (id, title, position, created_at, updated_at) VALUES ('t', 'Ticket', '80', 0, 7);
                 INSERT INTO ticket_links (id, ticket_id, kind, url, notion_id, snapshot, created_at)
                 VALUES ('l', 't', 'notion', 'https://www.notion.so/a', '0b7c1f7a2f0e4a579d6c3f1f0c5a9e33',
                         '{\"data\": {\"relatedPageIds\": [\"0b7c1f7a2f0e4a579d6c3f1f0c5a9e22\"]}}', 0);",
            )
            .unwrap();
            conn.pragma_update(None, "user_version", 5).unwrap();
        }
        let conn = open_existing(&path, &WORKSPACE).unwrap();
        let is_same: bool = conn
            .query_row(
                "SELECT notion_page_id IS NULL AND updated_at = 7 AND (SELECT NOT sync_tickets FROM chantiers)
                 FROM tickets",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!(is_same);

        // Offered for the chantier until its tickets are synced
        let offered = || -> i64 {
            conn.query_row("SELECT COUNT(*) FROM matching_tickets", [], |r| r.get(0))
                .unwrap()
        };
        assert_eq!(offered(), 1);
        conn.execute("UPDATE chantiers SET sync_tickets = 1", [])
            .unwrap();
        assert_eq!(offered(), 0);
    }

    #[test]
    fn a_workspace_keeps_its_sprints_as_they_are() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("workspace.sqlite3");
        create_outdated_test_database(&path, &WORKSPACE);
        {
            let conn = Connection::open(&path).unwrap();
            for migration in &WORKSPACE.migrations[..7] {
                conn.execute_batch(migration.up).unwrap();
            }
            conn.execute_batch(
                "INSERT INTO sprints (id, name, goal, start_day, end_day, created_at, updated_at)
                 VALUES ('s', 'Sprint 1', 'Ship it', '2026-12-21', '2027-01-01', 0, 7);
                 INSERT INTO notion_database (id, setup, tickets, created_at, updated_at)
                 VALUES (1, '{}', '{}', 0, 7);",
            )
            .unwrap();
            conn.pragma_update(None, "user_version", 7).unwrap();
        }
        let conn = open_existing(&path, &WORKSPACE).unwrap();
        let is_same: bool = conn
            .query_row(
                "SELECT sprints.goal = 'Ship it' AND sprints.updated_at = 7 AND notion_page_id IS NULL
                     AND setup = '{}' AND tickets = '{}' AND notion_database.sprints IS NULL
                 FROM sprints, notion_database",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!(is_same);
    }

    #[test]
    fn a_workspace_has_no_synced_sprint_at_first() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("workspace.sqlite3");
        create_outdated_test_database(&path, &WORKSPACE);
        {
            let conn = Connection::open(&path).unwrap();
            for migration in &WORKSPACE.migrations[..9] {
                conn.execute_batch(migration.up).unwrap();
            }
            conn.execute_batch(
                "INSERT INTO sprints (id, name, notion_page_id, start_day, end_day, created_at, updated_at)
                 VALUES ('s', 'Sprint 1', '0b7c1f7a2f0e4a579d6c3f1f0c5a9e44', '2026-12-21', '2027-01-01', 0, 7);
                 INSERT INTO chantiers (id, name, notion_page_id, sync_tickets, color, created_at, updated_at)
                 VALUES ('c', 'Export', '0b7c1f7a2f0e4a579d6c3f1f0c5a9e22', 1, 0, 0, 7);
                 INSERT INTO tickets (id, title, sprint_id, chantier_id, position, created_at, updated_at)
                 VALUES ('t', 'Ticket', 's', 'c', '80', 0, 7);",
            )
            .unwrap();
            conn.pragma_update(None, "user_version", 9).unwrap();
        }
        let conn = open_existing(&path, &WORKSPACE).unwrap();
        let is_same: bool = conn
            .query_row(
                "SELECT NOT sprints.sync_tickets AND NOT from_sprint AND chantiers.sync_tickets
                     AND sprints.updated_at = 7 AND chantiers.updated_at = 7 AND tickets.updated_at = 7
                 FROM tickets
                 JOIN sprints ON sprints.id = sprint_id
                 JOIN chantiers ON chantiers.id = chantier_id",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!(is_same);
    }

    #[test]
    fn a_ticket_is_in_the_sprints_of_its_pages() {
        let conn = open_test_database(&WORKSPACE);
        let [ours, other, next] = ["a", "b", "c"].map(|digit| digit.repeat(32));
        let of_page = |page: &str| format!(r#"{{"data": {{"relatedPageIds": ["{page}"]}}}}"#);
        conn.execute_batch(&format!(
            "INSERT INTO sprints (id, name, notion_page_id, start_day, end_day, created_at, updated_at, deleted_at)
             VALUES ('now', '1', '{ours}', '', '', 0, 0, NULL), ('next', '2', '{next}', '', '', 0, 0, NULL),
                    ('gone', '1', '{ours}', '', '', 0, 0, 1);
             UPDATE sprints SET sync_tickets = 1 WHERE id = 'next';
             INSERT INTO tickets (id, title, notion_page_id, position, completed_at, created_at, updated_at)
             VALUES ('synced', '', '{other}', '80', NULL, 0, 0), ('regular', '', NULL, '80', NULL, 0, 0),
                    ('done', '', NULL, '80', 1, 0, 0);
             INSERT INTO ticket_links (id, ticket_id, kind, url, notion_id, snapshot, created_at)
             VALUES ('1', 'synced', 'notion', 'a', '{other}', '{of_ours}', 0),
                    ('2', 'synced', 'notion', 'b', '{next}', '{of_next}', 0),
                    ('3', 'regular', 'notion', 'a', '{other}', '{of_ours}', 0),
                    ('4', 'regular', 'notion', 'b', '{next}', '{of_next}', 0),
                    ('5', 'regular', 'notion', 'c', '{ours}', NULL, 0),
                    ('6', 'done', 'notion', 'a', '{other}', '{of_ours}', 0);",
            of_ours = of_page(&ours),
            of_next = of_page(&next),
        ))
        .unwrap();
        let mut statement = conn
            .prepare(
                "SELECT ticket_id || ' ' || sprint_id || IIF(is_synced, ' (synced)', '')
                 FROM ticket_sprint_pages ORDER BY ticket_id, sprint_id",
            )
            .unwrap();
        let pairs = statement.query_map([], |row| row.get(0)).unwrap();
        let pairs: Vec<String> = pairs.collect::<rusqlite::Result<_>>().unwrap();
        assert_eq!(
            pairs,
            [
                "done now",
                "regular next (synced)",
                "regular now",
                "synced now"
            ]
        );
    }

    #[test]
    fn the_workspace_schema_supports_chantiers_from_notion() {
        let conn = open_test_database(&WORKSPACE);
        let page = "0b7c1f7a2f0e4a579d6c3f1f0c5a9e22";
        conn.execute_batch(&format!(
            "-- Two for a page, until a pull keeps one
             INSERT INTO chantiers (id, name, notion_page_id, color, created_at, updated_at)
             VALUES ('a', 'Export', '{page}', 0, 0, 0), ('b', 'Export', '{page}', 0, 0, 0);
             INSERT INTO notion_database (id, setup, created_at, updated_at) VALUES (1, NULL, 0, 0);
             INSERT INTO notion_database_state (data_source_id) VALUES ('d');
             INSERT INTO chantier_pages (page_id, fetched_at) VALUES ('{page}', 0);
             INSERT INTO notion_seen_pages (page_id, seen_at) VALUES ('{page}', 0);
             INSERT INTO tickets (id, title, position, created_at, updated_at) VALUES ('t', 'Ticket', '80', 0, 0);
             INSERT INTO chantier_refusals (page_id, ticket_id, refused_at) VALUES ('{page}', 't', 0);"
        ))
        .unwrap();
        for refused in [
            "UPDATE chantiers SET notion_page_id = 'short'",
            "INSERT INTO notion_database (id, created_at, updated_at) VALUES (2, 0, 0)",
            "UPDATE chantier_pages SET fetch_error = 'offline'",
            "INSERT INTO chantier_refusals SELECT page_id, 'missing', 0 FROM chantier_pages",
        ] {
            assert!(conn.execute(refused, []).is_err(), "{refused}");
        }
        conn.execute("DELETE FROM tickets", []).unwrap();
        let refusals: i64 = conn
            .query_row("SELECT COUNT(*) FROM chantier_refusals", [], |r| r.get(0))
            .unwrap();
        assert_eq!(refusals, 0);
    }

    #[test]
    fn the_workspace_schema_supports_teams_and_planning() {
        let conn = open_test_database(&WORKSPACE);
        conn.execute_batch(
            "INSERT INTO sprints (id, name, start_day, end_day, created_at, updated_at)
             VALUES ('s', 'Sprint 12', '2027-01-04', '2027-01-15', 0, 0);
             INSERT INTO chantiers (id, name, color, created_at, updated_at) VALUES ('c', 'Export', 0, 0, 0);
             INSERT INTO members (login, github_id) VALUES ('octocat', 583231);
             -- Without a day; and with references to what this workspace doesn't have
             INSERT INTO tickets (id, title, position, created_at, updated_at) VALUES ('backlog', 'Later', '80', 0, 0);
             INSERT INTO tickets
             (id, title, sprint_id, chantier_id, assignee, position, created_at, created_by, updated_at, updated_by)
             VALUES ('unknown', 'Pulled', 'missing', 'missing', 'octocat', '80', 0, 'octocat', 0, 'octocat');
             INSERT INTO ticket_tags (ticket_id, tag_id) VALUES ('unknown', 'missing');
             -- The same address, added by two teammates
             INSERT INTO ticket_links (id, ticket_id, url, kind, created_at)
             VALUES ('a', 'unknown', 'https://example.org/', 'url', 0),
                    ('b', 'unknown', 'https://example.org/', 'url', 0);
             INSERT INTO notes (day, content, created_at, updated_at) VALUES ('2026-12-21', 'Mine', 0, 0);
             INSERT INTO team_notes (author, day, content, created_at, updated_at)
             VALUES ('octocat', '2026-12-21', 'Theirs', 0, 0);
             INSERT INTO sync_files (link_id, path, base_content, base_revision) VALUES ('l', 'team.json', '{}', 'r1');
             INSERT INTO sync_files (link_id, path, proposed_content) VALUES ('l', 'members/octocat.json', '{}');
             INSERT INTO sync_conflicts (link_id, path, field, base_value, local_value, team_value)
             VALUES ('l', 'tickets/2026-12/unknown.json', 'title', '\"A\"', '\"B\"', '\"C\"');",
        )
        .unwrap();
        let shared: bool = conn
            .query_row("SELECT shared FROM notes", [], |r| r.get(0))
            .unwrap();
        assert!(!shared, "Notes are private by default");

        for refused in [
            "UPDATE tickets SET urgent = 2",
            "UPDATE tickets SET estimate = 3",
            "UPDATE tickets SET estimate = 0, estimate_unit = 'points'",
            "UPDATE ticket_links SET fetch_error = 'offline'",
            "UPDATE ticket_links SET current_url = url",
            "UPDATE ticket_links SET kind = 'notion'",
            "INSERT INTO sync_files (link_id, path) VALUES ('l', 'neither.json')",
        ] {
            assert!(conn.execute(refused, []).is_err(), "{refused}");
        }
    }

    #[test]
    fn open_names_the_people_of_the_synced_tickets() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("work.sqlite3");
        create_outdated_test_database(&path, &WORKSPACE);
        {
            let conn = Connection::open(&path).unwrap();
            for migration in &WORKSPACE.migrations[..12] {
                conn.execute_batch(migration.up).unwrap();
            }
            conn.pragma_update(None, "user_version", 12).unwrap();
            conn.execute(
                "INSERT INTO tickets (id, title, position, created_at, updated_at) VALUES ('t', 'T', '80', 0, 0)",
                [],
            )
            .unwrap();
            let add = |id: &str, fetched_at: i64, names: &str, ids: &str| {
                let data = format!(r#""assignees":{names},"synced":{{"personIds":{ids}}}"#);
                conn.execute(
                    "INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, snapshot, fetched_at, created_at)
                     VALUES (?1, 't', 'https://www.notion.so/' || ?1, 'notion', printf('%032s', ?1), ?2, ?3, 0)",
                    (id, format!(r#"{{"v":1,"data":{{{data}}}}}"#), fetched_at),
                )
                .unwrap();
            };
            add("a", 1, r#"["Mona","Zoe"]"#, r#"["u1","u2"]"#);
            add("b", 2, r#"["Mona P."]"#, r#"["u1"]"#);
            // Whose name is missing isn't known
            add("c", 3, r#"["Ada"]"#, r#"["u3","u4"]"#);
        }

        let conn = open_existing(&path, &WORKSPACE).unwrap();
        let mut statement = conn
            .prepare("SELECT id || ' ' || name FROM notion_people ORDER BY id")
            .unwrap();
        let people = statement.query_map([], |row| row.get(0)).unwrap();
        let people: Vec<String> = people.map(|row| row.unwrap()).collect();
        assert_eq!(people, ["u1 Mona P.", "u2 Zoe"]);
    }
}
