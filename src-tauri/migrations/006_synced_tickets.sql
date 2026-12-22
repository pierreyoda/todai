-- Tickets that come from Notion with their chantier: see `openspec/changes/notion-tickets/design.md`.
--
-- The Notion page of a synced ticket, which its title, its progress and its weight come from: its ID, 32 lowercase hex
-- digits. NULL for any other ticket, even with a link to a page. A ticket that the user deleted keeps it, so as not to
-- be created again; one that the synchronization deleted doesn't, so as to come back with its page. Not unique: a
-- teammate can have added the same page, until the pull that finds it keeps one of both.
ALTER TABLE tickets
ADD COLUMN notion_page_id TEXT CHECK (length(notion_page_id) = 32);

CREATE INDEX idx_tickets_notion_page ON tickets (notion_page_id)
WHERE
  notion_page_id IS NOT NULL;

-- Whether the tickets of its page are kept in it. Only with a `notion_page_id`: checked in Rust, as merging one changed
-- by each side could otherwise fail a synchronization.
ALTER TABLE chantiers
ADD COLUMN sync_tickets INTEGER NOT NULL DEFAULT 0 CHECK (sync_tickets IN (0, 1));

-- The database of the tickets, its columns and its finished statuses, as JSON (see `team::files::NotionTickets`). NULL
-- until the tickets of a chantier are synced.
ALTER TABLE notion_database
ADD COLUMN tickets TEXT;

-- When the tickets of the page of a chantier were last read. Never shared.
CREATE TABLE
  chantier_ticket_checks (
    page_id TEXT PRIMARY KEY CHECK (length(page_id) = 32),
    -- Those that changed, and all of them. NULL until then.
    checked_at INTEGER,
    fully_checked_at INTEGER,
    -- The setup they were read with: `notion_database.tickets` at the time.
    setup TEXT
  );

-- As before, but for the chantiers whose tickets are synced: the user picked those to keep when starting it.
DROP VIEW matching_tickets;

CREATE VIEW
  matching_tickets AS
SELECT DISTINCT
  related.value AS page_id,
  tickets.id AS ticket_id
FROM
  ticket_links
  JOIN tickets ON tickets.id = ticket_links.ticket_id
  JOIN json_each(ticket_links.snapshot, '$.data.relatedPageIds') AS related
WHERE
  ticket_links.kind = 'notion'
  AND tickets.deleted_at IS NULL
  AND NOT EXISTS (
    SELECT 1 FROM chantiers WHERE chantiers.id = tickets.chantier_id AND chantiers.deleted_at IS NULL
  )
  AND NOT EXISTS (
    SELECT 1 FROM chantiers
    WHERE chantiers.notion_page_id = related.value AND chantiers.sync_tickets AND chantiers.deleted_at IS NULL
  )
  AND NOT EXISTS (
    SELECT 1 FROM chantier_refusals
    WHERE chantier_refusals.page_id = related.value AND chantier_refusals.ticket_id = tickets.id
  );
