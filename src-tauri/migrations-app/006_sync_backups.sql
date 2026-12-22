-- Adds the kinds 'pre_pull' and 'pre_discard'. SQLite can't change a CHECK: the table is made again, with its rows.
CREATE TABLE
  new_workspace_backups (
    -- UUIDv7.
    id TEXT PRIMARY KEY,
    -- Rows go with their workspace; their files are only deleted if asked when removing it.
    workspace_id TEXT NOT NULL REFERENCES workspaces (id) ON DELETE CASCADE,
    -- Absolute and canonical path of the backup file: <app data>/backups/<workspace id>/<file>.sqlite3.
    path TEXT NOT NULL UNIQUE,
    -- 'manual', 'automatic' (pruned beyond the workspace's auto_backup_keep), 'pre_migration' (before migrating the
    -- workspace's database to a newer version of todai), 'pre_restore' (its state before restoring another backup),
    -- 'pre_pull' (before its team's changes, pruned like the automatic ones) or 'pre_discard' (before discarding the
    -- changes of a closed proposal).
    kind TEXT NOT NULL CHECK (
      kind IN (
        'manual',
        'automatic',
        'pre_migration',
        'pre_restore',
        'pre_pull',
        'pre_discard'
      )
    ),
    created_at INTEGER NOT NULL
  );

INSERT INTO
  new_workspace_backups (id, workspace_id, path, kind, created_at)
SELECT
  id,
  workspace_id,
  path,
  kind,
  created_at
FROM
  workspace_backups;

DROP TABLE workspace_backups;

ALTER TABLE new_workspace_backups
RENAME TO workspace_backups;

-- A workspace's backups by date; also covers the cascade from workspaces.
CREATE INDEX idx_workspace_backups_workspace ON workspace_backups (workspace_id, created_at);
