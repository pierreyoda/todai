-- The times that the `up` removes don't come back: the tickets are read again.
ALTER TABLE notion_ticket_statuses DROP COLUMN dates;
ALTER TABLE notion_ticket_statuses DROP COLUMN date_columns;
