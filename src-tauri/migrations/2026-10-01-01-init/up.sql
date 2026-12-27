-- A workspace, which can be shared with a team: see `openspec/changes/team-sharing/design.md`.
--
-- The IDs of a ticket's sprint, chantier and tags are not foreign keys: a team's file can refer to an item that this
-- workspace doesn't have (yet). Such references are kept, and ignored when reading.
--
-- `created_by` and `updated_by` are GitHub usernames, in lowercase: NULL in a local workspace, or for what the user
-- changed since the last synchronization.
CREATE TABLE
  tickets (
    -- UUIDv7, generated in Rust.
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    -- Markdown.
    description TEXT,
    -- 'YYYY-MM-DD', local date. NULL while it's not planned on a day.
    day TEXT,
    sprint_id TEXT,
    chantier_id TEXT,
    -- A GitHub username, in lowercase.
    assignee TEXT,
    -- Positive; in `estimate_unit`.
    estimate INTEGER CHECK (estimate > 0),
    -- 'minutes' or 'points'; set exactly when `estimate` is.
    estimate_unit TEXT CHECK (estimate_unit IN ('minutes', 'points')),
    -- Shown in the list, and in the board's "Urgent" column until started.
    urgent INTEGER NOT NULL DEFAULT 0 CHECK (urgent IN (0, 1)),
    -- Fractional index key. Two tickets can have the same one after a synchronization: their ID then decides.
    position TEXT NOT NULL,
    -- When it was put in the board's "Doing" column: NULL before, or once put back. Kept once completed, so that
    -- reopened, it's back in "Doing".
    started_at INTEGER,
    -- NULL until it's completed.
    completed_at INTEGER,
    created_at INTEGER NOT NULL,
    created_by TEXT,
    updated_at INTEGER NOT NULL,
    updated_by TEXT,
    -- Set on delete; row is kept.
    deleted_at INTEGER,
    CHECK ((estimate IS NULL) = (estimate_unit IS NULL))
  );

CREATE INDEX idx_tickets_day ON tickets (day, position)
WHERE
  deleted_at IS NULL;

CREATE INDEX idx_tickets_sprint ON tickets (sprint_id, position)
WHERE
  deleted_at IS NULL;

CREATE INDEX idx_tickets_chantier ON tickets (chantier_id, position)
WHERE
  deleted_at IS NULL;

-- Deleted ones included: they keep their position, to get it back when restored.
CREATE INDEX idx_tickets_position ON tickets (position);

CREATE TABLE
  tags (
    -- UUIDv7, generated in Rust.
    id TEXT PRIMARY KEY,
    -- Trimmed in Rust. Not unique.
    name TEXT NOT NULL COLLATE NOCASE,
    -- 0xRRGGBB.
    color INTEGER NOT NULL CHECK (color BETWEEN 0 AND 0xFFFFFF),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    updated_by TEXT,
    -- Set on delete; row and its ticket_tags are kept.
    deleted_at INTEGER
  );

CREATE INDEX idx_tags_name ON tags (name)
WHERE
  deleted_at IS NULL;

CREATE TABLE
  ticket_tags (
    ticket_id TEXT NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL,
    PRIMARY KEY (ticket_id, tag_id)
  ) WITHOUT ROWID;

-- The primary key covers lookups by ticket; this one covers lookups by tag.
CREATE INDEX idx_ticket_tags_tag ON ticket_tags (tag_id);

-- Its days are inclusive. That the end isn't before the start is checked in Rust, when the user sets them: merging one
-- changed by each side could otherwise fail a synchronization.
CREATE TABLE
  sprints (
    -- UUIDv7, generated in Rust.
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    goal TEXT,
    -- 'YYYY-MM-DD', as is `end_day`.
    start_day TEXT NOT NULL,
    end_day TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    updated_by TEXT,
    -- Set on delete; row is kept, as are its tickets' references to it.
    deleted_at INTEGER
  );

CREATE TABLE
  chantiers (
    -- UUIDv7, generated in Rust.
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    -- Markdown.
    description TEXT,
    -- 0xRRGGBB.
    color INTEGER NOT NULL CHECK (color BETWEEN 0 AND 0xFFFFFF),
    -- NULL until it's completed.
    completed_at INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    updated_by TEXT,
    -- Set on delete; row is kept, as are its tickets' references to it.
    deleted_at INTEGER
  );

-- The members of the workspace's team, as last synchronized: none in a local workspace.
CREATE TABLE
  members (
    -- GitHub username, in lowercase.
    login TEXT PRIMARY KEY,
    -- GitHub's ID of the user, which stays the same when they change their username.
    github_id INTEGER NOT NULL,
    name TEXT
  );

CREATE TABLE
  ticket_links (
    -- UUIDv7, generated in Rust.
    id TEXT PRIMARY KEY,
    -- Kept while its ticket is deleted, so that it comes back when restored.
    ticket_id TEXT NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
    -- The address the user added, normalized in Rust, e.g. a pull request's URL without its tab (`/files`...). It never
    -- changes. Two teammates can add the same one: that a ticket has it once is checked in Rust, when adding it.
    url TEXT NOT NULL,
    -- Where GitHub or Notion last said it is, if elsewhere (e.g. in a renamed repository). Everything from here to
    -- `fetch_error` only concerns this workspace, and is never shared.
    current_url TEXT CHECK (current_url <> url),
    -- 'github_pull', 'github_issue', 'notion' or 'url': recognized from the current address in Rust.
    kind TEXT NOT NULL CHECK (kind IN ('github_pull', 'github_issue', 'notion', 'url')),
    -- The pull request or issue: set exactly for the GitHub kinds.
    github_owner TEXT,
    github_repo TEXT,
    github_number INTEGER CHECK (github_number > 0),
    -- The Notion page's (or database's) ID, 32 lowercase hex digits: set exactly for the Notion kind.
    notion_id TEXT CHECK (length(notion_id) = 32),
    -- What its provider last told about it, as JSON (see `links::snapshot`). Kept when fetching it again fails, so that
    -- the link still shows its last known status.
    snapshot TEXT,
    -- When its provider last answered about it, whether it could see it or not.
    fetched_at INTEGER,
    -- Why its provider's last answer had nothing about it: 'no_access' (missing, deleted, or private to others) or
    -- 'sso_required' (its organization requires single sign-on, which the token isn't authorized for).
    fetch_error TEXT CHECK (fetch_error IN ('no_access', 'sso_required')),
    created_at INTEGER NOT NULL,
    CHECK ((kind IN ('github_pull', 'github_issue')) = (github_owner IS NOT NULL)),
    CHECK ((github_owner IS NULL) = (github_repo IS NULL)),
    CHECK ((github_owner IS NULL) = (github_number IS NULL)),
    CHECK ((kind = 'notion') = (notion_id IS NOT NULL))
  );

CREATE INDEX idx_ticket_links_ticket ON ticket_links (ticket_id);

-- Which values of which column of a Notion database mean its pages are done: one rule per database (per data source,
-- in Notion's terms), overriding Notion's own Status groups (a page is done once in its Complete group, by default).
CREATE TABLE
  notion_done_rules (
    data_source_id TEXT PRIMARY KEY,
    -- The database's title when the rule was set, as shown in the settings.
    database_title TEXT NOT NULL,
    -- The column, by Notion's ID (which stays the same when renamed), with its name when the rule was set.
    property_id TEXT NOT NULL CHECK (property_id <> ''),
    property_name TEXT NOT NULL,
    property_kind TEXT NOT NULL CHECK (property_kind IN ('status', 'select', 'multi_select', 'checkbox')),
    -- The options meaning done, as a JSON array of {"id", "name"}: by their ID, which stays the same when renamed. Empty
    -- for a checkbox, which is done when checked.
    done_options TEXT NOT NULL,
    updated_at INTEGER NOT NULL
  );

-- The user's own notes.
CREATE TABLE
  notes (
    -- 'YYYY-MM-DD', local date: at most one note per day.
    day TEXT PRIMARY KEY,
    -- Markdown. A note emptied (blank) is deleted rather than kept empty.
    content TEXT NOT NULL CHECK (content <> ''),
    -- Whether the user shares it with the team: a note is private until then.
    shared INTEGER NOT NULL DEFAULT 0 CHECK (shared IN (0, 1)),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
  );

-- The notes that teammates share, as last synchronized: read-only, and apart from the user's, so that these are never
-- published by mistake nor replaced.
CREATE TABLE
  team_notes (
    -- GitHub username, in lowercase.
    author TEXT NOT NULL,
    -- 'YYYY-MM-DD', the author's local date.
    day TEXT NOT NULL,
    -- Markdown.
    content TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (author, day)
  );

CREATE INDEX idx_team_notes_day ON team_notes (day);

-- The files of the team folder, as last synchronized: local changes are what differs from them. Only the rows of the
-- workspace's current link count, whose ID is in the app database: those of another one come e.g. from a backup.
CREATE TABLE
  sync_files (
    link_id TEXT NOT NULL,
    -- In the team folder, e.g. 'tickets/2026-12/<id>.json'.
    path TEXT NOT NULL,
    -- Its last correct content in the team version, and its current revision there: both NULL while it's not in it (only
    -- proposed). The content alone is NULL if it was never correct.
    base_content TEXT,
    base_revision TEXT,
    -- What the user's open proposal (e.g. a pull request) makes of it: NULL if it doesn't change it.
    proposed_content TEXT,
    -- Why its content was ignored, if it's incorrect: it's then never overwritten.
    error TEXT,
    PRIMARY KEY (link_id, path),
    CHECK (base_content IS NULL OR base_revision IS NOT NULL),
    CHECK (base_revision IS NOT NULL OR proposed_content IS NOT NULL)
  );

-- The fields that both the user and the team changed to different values, until the user picks one. Values are JSON.
CREATE TABLE
  sync_conflicts (
    link_id TEXT NOT NULL,
    path TEXT NOT NULL,
    field TEXT NOT NULL,
    base_value TEXT NOT NULL,
    local_value TEXT NOT NULL,
    team_value TEXT NOT NULL,
    -- Who made the team's change, if known: a GitHub username, in lowercase.
    team_author TEXT,
    PRIMARY KEY (link_id, path, field)
  ) WITHOUT ROWID;

-- Full-text indexes of the tickets (title and description) and of the user's notes, for the calendar's search. Case and
-- accents are ignored: "evenement" finds "Événement".
--
-- Each keeps its own copy of the text, keyed by its row's ID, rather than reading it from `tickets` or `notes` (an
-- "external content" table, keyed by their rowids): their primary keys are text, so their rowids can change with a
-- VACUUM (e.g. the backups' `VACUUM INTO`), which would point such an index at the wrong rows.
--
-- Deleted tickets stay indexed, as their rows are kept: the search leaves them out, and finds them again once restored.
CREATE VIRTUAL TABLE tickets_search USING fts5 (
  ticket_id UNINDEXED,
  title,
  description,
  tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TRIGGER tickets_search_insert AFTER INSERT ON tickets BEGIN
INSERT INTO
  tickets_search (ticket_id, title, description)
VALUES
  (new.id, new.title, COALESCE(new.description, ''));

END;

-- Only when what's indexed changes, not e.g. when a ticket is completed or reordered
CREATE TRIGGER tickets_search_update AFTER
UPDATE OF title,
description ON tickets BEGIN
UPDATE tickets_search
SET
  title = new.title,
  description = COALESCE(new.description, '')
WHERE
  ticket_id = new.id;

END;

CREATE TRIGGER tickets_search_delete AFTER DELETE ON tickets BEGIN
DELETE FROM tickets_search
WHERE
  ticket_id = old.id;

END;

CREATE VIRTUAL TABLE notes_search USING fts5 (
  day UNINDEXED,
  content,
  tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TRIGGER notes_search_insert AFTER INSERT ON notes BEGIN
INSERT INTO
  notes_search (day, content)
VALUES
  (new.day, new.content);

END;

CREATE TRIGGER notes_search_update AFTER
UPDATE OF content ON notes BEGIN
UPDATE notes_search
SET
  content = new.content
WHERE
  day = new.day;

END;

CREATE TRIGGER notes_search_delete AFTER DELETE ON notes BEGIN
DELETE FROM notes_search
WHERE
  day = old.day;

END;
