-- Sprints that come from a Notion database: see `openspec/changes/notion-sprints/design.md`.
--
-- Only `sprints` and `notion_database` are shared with the team.
--
-- The Notion page of a sprint, which its name and its days come from: its ID, 32 lowercase hex digits. NULL for one that
-- is only in todai, and once it's deleted here: its page can then come back with another one. Not unique: a teammate can
-- have added the same page, until the pull that finds it keeps one of both.
ALTER TABLE sprints
ADD COLUMN notion_page_id TEXT CHECK (length(notion_page_id) = 32);

CREATE INDEX idx_sprints_notion_page ON sprints (notion_page_id)
WHERE
  notion_page_id IS NOT NULL;

-- The database of the sprints and its columns, as JSON (see `team::files::NotionSprints`). NULL until the user picks it.
ALTER TABLE notion_database
ADD COLUMN sprints TEXT;

-- What only this workspace knows of the database of the sprints. No row until its pages are read.
CREATE TABLE
  notion_sprint_state (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    -- When its pages were last read.
    checked_at INTEGER NOT NULL,
    -- The setup they were read with: `notion_database.sprints` at the time.
    setup TEXT NOT NULL,
    -- Whether its date columns were still there: without them, the sprints stay as they are.
    has_columns INTEGER NOT NULL CHECK (has_columns IN (0, 1))
  );

-- The pages of sprints that Notion didn't give anymore the last time: in its trash, or in another database.
CREATE TABLE
  gone_sprint_pages (page_id TEXT PRIMARY KEY CHECK (length(page_id) = 32)) WITHOUT ROWID;

-- The tickets that the user refused to move to the sprint of a page.
CREATE TABLE
  sprint_refusals (
    page_id TEXT NOT NULL CHECK (length(page_id) = 32),
    ticket_id TEXT NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
    refused_at INTEGER NOT NULL,
    PRIMARY KEY (page_id, ticket_id)
  ) WITHOUT ROWID;

-- The sprints that each incomplete ticket is in, in Notion: those of its page if it's synced, else of any page it has a
-- link to.
CREATE VIEW
  ticket_sprint_pages AS
SELECT DISTINCT
  tickets.id AS ticket_id,
  sprints.id AS sprint_id,
  sprints.notion_page_id AS page_id
FROM
  ticket_links
  JOIN tickets ON tickets.id = ticket_links.ticket_id
  JOIN json_each(ticket_links.snapshot, '$.data.relatedPageIds') AS related
  JOIN sprints ON sprints.notion_page_id = related.value
WHERE
  ticket_links.kind = 'notion'
  AND (tickets.notion_page_id IS NULL OR tickets.notion_page_id = ticket_links.notion_id)
  AND tickets.completed_at IS NULL
  AND tickets.deleted_at IS NULL
  AND sprints.deleted_at IS NULL;
