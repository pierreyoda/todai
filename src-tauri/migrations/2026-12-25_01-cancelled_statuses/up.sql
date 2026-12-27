-- The statuses whose tickets are cancelled, by Notion's ID, as JSON: the progress leaves them out. NULL until the user
-- picks them: they're then found by their names. Never shared.
ALTER TABLE notion_ticket_statuses
ADD COLUMN cancelled TEXT;
