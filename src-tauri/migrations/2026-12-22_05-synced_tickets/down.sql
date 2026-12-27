DROP VIEW matching_tickets;
DROP TABLE chantier_ticket_checks;
ALTER TABLE notion_database DROP COLUMN tickets;
ALTER TABLE chantiers DROP COLUMN sync_tickets;
DROP INDEX idx_tickets_notion_page;
ALTER TABLE tickets DROP COLUMN notion_page_id;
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
    SELECT 1 FROM chantier_refusals
    WHERE chantier_refusals.page_id = related.value AND chantier_refusals.ticket_id = tickets.id
  );
