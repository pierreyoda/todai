-- The tickets to offer for the chantier of a page: one of their own pages is related to it in Notion, they have no
-- chantier, and the user didn't refuse them for it. A deleted chantier is ignored, as everywhere.
DROP VIEW IF EXISTS matching_tickets;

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
