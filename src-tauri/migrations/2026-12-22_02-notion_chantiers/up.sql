-- Chantiers that come from a Notion database: see `openspec/changes/notion-chantiers/design.md`.
--
-- Only `chantiers` and `notion_database` are shared with the team. The other tables are about what this workspace read
-- and what its user answered: they have the IDs of Notion's pages rather than those of chantiers, so that they stay
-- correct when a synchronization keeps another chantier for the same page.
--
-- The Notion page of a chantier: its ID, 32 lowercase hex digits, or NULL if it's only in todai. A deleted chantier
-- keeps it, for its page to be imported again. Not unique: a teammate can have added the same page, until the pull that
-- finds it keeps one of both.
ALTER TABLE chantiers
ADD COLUMN notion_page_id TEXT CHECK (length(notion_page_id) = 32);

-- The Notion database that chantiers are imported from: at most one.
CREATE TABLE
  notion_database (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    -- Its ID, its title, its columns and its finished statuses, as JSON (see `team::files::NotionDatabase`). NULL once
    -- it's not used anymore: teammates have to know.
    setup TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    updated_by TEXT
  );

-- What only this workspace knows of a Notion database. Kept when it uses another one, to be found again if it's back.
CREATE TABLE
  notion_database_state (
    data_source_id TEXT PRIMARY KEY,
    -- When its pages were last read: those that changed, and all of them. NULL until then.
    checked_at INTEGER,
    fully_checked_at INTEGER,
    -- The user's filters of the import window, as JSON: they also tell what to suggest. NULL until the first import.
    filters TEXT,
    -- Whether to suggest the new pages that match them.
    suggests INTEGER NOT NULL DEFAULT 1 CHECK (suggests IN (0, 1))
  );

-- What Notion last told about the pages of chantiers.
CREATE TABLE
  chantier_pages (
    page_id TEXT PRIMARY KEY CHECK (length(page_id) = 32),
    -- Its values, as JSON. Kept when Notion doesn't give the page anymore, to still show the last known ones.
    snapshot TEXT,
    -- When Notion last answered about it, whether it gave the page or not.
    fetched_at INTEGER NOT NULL,
    -- Why its last answer didn't have the page: 'no_access' (deleted, moved, or not shared with the token).
    fetch_error TEXT CHECK (fetch_error IN ('no_access'))
  );

-- The pages that the user already saw in the import window, or refused: they're not suggested.
CREATE TABLE
  notion_seen_pages (
    page_id TEXT PRIMARY KEY CHECK (length(page_id) = 32),
    seen_at INTEGER NOT NULL
  );

-- The tickets that the user refused to add to the chantier of a page.
CREATE TABLE
  chantier_refusals (
    page_id TEXT NOT NULL CHECK (length(page_id) = 32),
    ticket_id TEXT NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
    refused_at INTEGER NOT NULL,
    PRIMARY KEY (page_id, ticket_id)
  ) WITHOUT ROWID;
