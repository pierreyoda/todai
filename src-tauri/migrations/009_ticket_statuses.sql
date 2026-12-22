-- The statuses that the tickets of a Notion database can have, by the column that tells them. Kept when the workspace
-- uses another one, to be found again if it's back. Never shared.
CREATE TABLE
  notion_ticket_statuses (
    data_source_id TEXT NOT NULL,
    column_id TEXT NOT NULL,
    -- As Notion last told, as JSON: in its order.
    statuses TEXT NOT NULL,
    -- The user's own order and the hidden ones, as JSON. NULL to follow Notion's.
    arrangement TEXT,
    PRIMARY KEY (data_source_id, column_id)
  ) WITHOUT ROWID;
