-- The statuses whose tickets are almost done, by Notion's ID, as JSON: the progress bars tell them apart. NULL until the
-- user picks them: they're then found by their names. Never shared.
ALTER TABLE notion_ticket_statuses
ADD COLUMN almost_done TEXT;
