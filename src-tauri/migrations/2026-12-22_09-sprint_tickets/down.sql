DROP VIEW ticket_sprint_pages;
DROP TABLE sprint_ticket_checks;
ALTER TABLE chantiers DROP COLUMN from_sprint;
ALTER TABLE sprints DROP COLUMN sync_tickets;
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
