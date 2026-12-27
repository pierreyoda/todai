-- The people of the tickets in Notion, by Notion's ID, as last told. Never shared.
CREATE TABLE
  notion_people (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL
  ) WITHOUT ROWID;

-- Those of the tickets that are already there. A ticket keeps the names of its first few people only, without those that
-- Notion doesn't name: its names are only those of its IDs when there are as many.
INSERT
OR IGNORE INTO notion_people (id, name)
SELECT
  people.value,
  json_extract(snapshot, '$.data.assignees[' || people.key || ']')
FROM
  ticket_links,
  json_each(snapshot, '$.data.synced.personIds') AS people
WHERE
  kind = 'notion'
  AND json_array_length(snapshot, '$.data.assignees') = json_array_length(snapshot, '$.data.synced.personIds')
ORDER BY
  fetched_at DESC;

-- The people that the user picked for Team Recap, each one a column of it.
CREATE TABLE
  recap_people (
    id TEXT PRIMARY KEY,
    -- As when the choice last changed: `notion_people` may have a newer one.
    name TEXT NOT NULL,
    -- The member of the team who's the same person, if there's one: in lowercase, as in `members`.
    github_login TEXT UNIQUE,
    position INTEGER NOT NULL
  ) WITHOUT ROWID;

-- When they were picked, and by whom: a single row, once they have been.
CREATE TABLE
  recap_state (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    updated_by TEXT
  );
