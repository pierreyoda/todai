-- When a ticket got its status, as Notion keeps it in a date column by status, for the charts: see
-- `openspec/changes/planning-charts/design.md`. Never shared.
--
-- The date columns of the database, as Notion last told, as a JSON array of {"id", "name"}. NULL until then.
ALTER TABLE notion_ticket_statuses
ADD COLUMN date_columns TEXT;

-- The column of each status, by Notion's IDs, as a JSON object: null for a status without one. NULL until the user picks
-- them: they're then found by their names.
ALTER TABLE notion_ticket_statuses
ADD COLUMN dates TEXT;

-- The tickets read before don't have their dates: they're all to be read again.
UPDATE chantier_ticket_checks
SET
  fully_checked_at = NULL;

UPDATE sprint_ticket_checks
SET
  fully_checked_at = NULL;
