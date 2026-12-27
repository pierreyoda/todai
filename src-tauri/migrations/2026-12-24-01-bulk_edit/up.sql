-- What a bulk edit of the synced tickets changes in Notion, by their database: see
-- `openspec/changes/bulk-edit-notion/design.md`. Kept when the workspace uses another database, to be found again if it's
-- back. Never shared.
CREATE TABLE
  notion_bulk_edits (
    data_source_id TEXT PRIMARY KEY,
    -- The column and the options that it can be set to, as JSON (see `commands::bulk_edit::BulkEdit`).
    setup TEXT NOT NULL
  ) WITHOUT ROWID;
