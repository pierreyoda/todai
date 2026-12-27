-- Removes the entries of the `pre_pull` and `pre_discard` backups, which the old table refuses. Their files stay.
CREATE TABLE
  old_workspace_backups (
    id TEXT PRIMARY KEY,
    workspace_id TEXT NOT NULL REFERENCES workspaces (id) ON DELETE CASCADE,
    path TEXT NOT NULL UNIQUE,
    kind TEXT NOT NULL CHECK (kind IN ('manual', 'automatic', 'pre_migration', 'pre_restore')),
    created_at INTEGER NOT NULL
  );

INSERT INTO
  old_workspace_backups (id, workspace_id, path, kind, created_at)
SELECT
  id,
  workspace_id,
  path,
  kind,
  created_at
FROM
  workspace_backups
WHERE
  kind NOT IN ('pre_pull', 'pre_discard');

DROP TABLE workspace_backups;

ALTER TABLE old_workspace_backups
RENAME TO workspace_backups;

CREATE INDEX idx_workspace_backups_workspace ON workspace_backups (workspace_id, created_at);
