-- Tickets that come from Notion with their sprint: see `openspec/changes/notion-sprint-tickets/design.md`.
--
-- Whether the tickets of its page are kept in it. Only with a `notion_page_id`: checked in Rust, as for the chantiers.
ALTER TABLE sprints
ADD COLUMN sync_tickets INTEGER NOT NULL DEFAULT 0 CHECK (sync_tickets IN (0, 1));

-- Whether it's only there for the tickets of a synced sprint, rather than picked by a user. Only with a
-- `notion_page_id`, and without `sync_tickets`: also checked in Rust.
ALTER TABLE chantiers
ADD COLUMN from_sprint INTEGER NOT NULL DEFAULT 0 CHECK (from_sprint IN (0, 1));

-- When the tickets of the page of a sprint were last read, as `chantier_ticket_checks`. Never shared.
CREATE TABLE
  sprint_ticket_checks (
    page_id TEXT PRIMARY KEY CHECK (length(page_id) = 32),
    checked_at INTEGER,
    fully_checked_at INTEGER,
    setup TEXT
  );

-- As before, but with the complete tickets, and with whether the tickets of each sprint are synced.
DROP VIEW ticket_sprint_pages;

CREATE VIEW
  ticket_sprint_pages AS
SELECT DISTINCT
  tickets.id AS ticket_id,
  sprints.id AS sprint_id,
  sprints.notion_page_id AS page_id,
  sprints.sync_tickets AS is_synced
FROM
  ticket_links
  JOIN tickets ON tickets.id = ticket_links.ticket_id
  JOIN json_each(ticket_links.snapshot, '$.data.relatedPageIds') AS related
  JOIN sprints ON sprints.notion_page_id = related.value
WHERE
  ticket_links.kind = 'notion'
  AND (tickets.notion_page_id IS NULL OR tickets.notion_page_id = ticket_links.notion_id)
  AND tickets.deleted_at IS NULL
  AND sprints.deleted_at IS NULL;
