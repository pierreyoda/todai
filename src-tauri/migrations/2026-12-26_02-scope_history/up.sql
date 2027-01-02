-- When each ticket entered and left a sprint or a chantier, for the charts: see `openspec/changes/planning-charts/design.md`.
-- Never shared.
CREATE TABLE
  ticket_stays (
    ticket_id TEXT NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('sprint', 'chantier')),
    group_id TEXT NOT NULL,
    -- NULL if it was there before todai recorded it.
    joined_at INTEGER,
    -- NULL while it's there.
    left_at INTEGER
  );

-- Not one by group: each synced ticket would pay for it, and reading them all for a chart is fast.
CREATE INDEX idx_ticket_stays_ticket ON ticket_stays (ticket_id, kind);

-- Since when the stays of a sprint or of a chantier are recorded.
CREATE TABLE
  scope_records (
    kind TEXT NOT NULL CHECK (kind IN ('sprint', 'chantier')),
    group_id TEXT NOT NULL,
    started_at INTEGER NOT NULL,
    -- Whether Notion gave all its tickets since they're synced: that they all come at once isn't a change of its scope.
    is_read INTEGER NOT NULL DEFAULT 0 CHECK (is_read IN (0, 1)),
    PRIMARY KEY (kind, group_id)
  ) WITHOUT ROWID;

INSERT INTO
  scope_records (kind, group_id, started_at, is_read)
SELECT
  'sprint',
  id,
  unixepoch(),
  sync_tickets
  AND EXISTS (
    SELECT
      1
    FROM
      sprint_ticket_checks
    WHERE
      page_id = sprints.notion_page_id
  )
FROM
  sprints;

INSERT INTO
  scope_records (kind, group_id, started_at, is_read)
SELECT
  'chantier',
  id,
  unixepoch(),
  sync_tickets
  AND EXISTS (
    SELECT
      1
    FROM
      chantier_ticket_checks
    WHERE
      page_id = chantiers.notion_page_id
  )
FROM
  chantiers;

INSERT INTO
  ticket_stays (ticket_id, kind, group_id)
SELECT
  id,
  'sprint',
  sprint_id
FROM
  tickets
WHERE
  sprint_id IS NOT NULL
  AND deleted_at IS NULL;

INSERT INTO
  ticket_stays (ticket_id, kind, group_id)
SELECT
  id,
  'chantier',
  chantier_id
FROM
  tickets
WHERE
  chantier_id IS NOT NULL
  AND deleted_at IS NULL;

-- By this computer's clock: what the team or Notion gives with a new one was there before.
CREATE TRIGGER scope_records_sprint_insert AFTER INSERT ON sprints BEGIN
INSERT OR IGNORE INTO
  scope_records (kind, group_id, started_at)
VALUES
  ('sprint', new.id, unixepoch());

END;

CREATE TRIGGER scope_records_chantier_insert AFTER INSERT ON chantiers BEGIN
INSERT OR IGNORE INTO
  scope_records (kind, group_id, started_at)
VALUES
  ('chantier', new.id, unixepoch());

END;

-- Synced again later, its tickets will all come at once again.
CREATE TRIGGER scope_records_sprint_update AFTER
UPDATE OF sync_tickets ON sprints WHEN old.sync_tickets
AND NOT new.sync_tickets BEGIN
UPDATE scope_records
SET
  is_read = 0
WHERE
  kind = 'sprint'
  AND group_id = new.id;

END;

CREATE TRIGGER scope_records_chantier_update AFTER
UPDATE OF sync_tickets ON chantiers WHEN old.sync_tickets
AND NOT new.sync_tickets BEGIN
UPDATE scope_records
SET
  is_read = 0
WHERE
  kind = 'chantier'
  AND group_id = new.id;

END;

-- Whoever changes a ticket. When it entered isn't known if it was before the record started.
CREATE TRIGGER ticket_stays_insert AFTER INSERT ON tickets WHEN new.deleted_at IS NULL BEGIN
INSERT INTO
  ticket_stays (ticket_id, kind, group_id, joined_at)
SELECT
  new.id,
  'sprint',
  new.sprint_id,
  (
    SELECT
      new.updated_at
    FROM
      scope_records
    WHERE
      kind = 'sprint'
      AND group_id = new.sprint_id
      AND started_at < new.updated_at
  )
WHERE
  new.sprint_id IS NOT NULL;

INSERT INTO
  ticket_stays (ticket_id, kind, group_id, joined_at)
SELECT
  new.id,
  'chantier',
  new.chantier_id,
  (
    SELECT
      new.updated_at
    FROM
      scope_records
    WHERE
      kind = 'chantier'
      AND group_id = new.chantier_id
      AND started_at < new.updated_at
  )
WHERE
  new.chantier_id IS NOT NULL;

END;

CREATE TRIGGER ticket_stays_sprint_update AFTER
UPDATE OF sprint_id,
deleted_at ON tickets WHEN old.sprint_id IS NOT new.sprint_id
OR (old.deleted_at IS NULL) <> (new.deleted_at IS NULL) BEGIN
UPDATE ticket_stays
SET
  left_at = MAX(new.updated_at, COALESCE(joined_at, 0))
WHERE
  ticket_id = new.id
  AND kind = 'sprint'
  AND left_at IS NULL;

INSERT INTO
  ticket_stays (ticket_id, kind, group_id, joined_at)
SELECT
  new.id,
  'sprint',
  new.sprint_id,
  (
    SELECT
      new.updated_at
    FROM
      scope_records
    WHERE
      kind = 'sprint'
      AND group_id = new.sprint_id
      AND started_at < new.updated_at
  )
WHERE
  new.sprint_id IS NOT NULL
  AND new.deleted_at IS NULL;

END;

CREATE TRIGGER ticket_stays_chantier_update AFTER
UPDATE OF chantier_id,
deleted_at ON tickets WHEN old.chantier_id IS NOT new.chantier_id
OR (old.deleted_at IS NULL) <> (new.deleted_at IS NULL) BEGIN
UPDATE ticket_stays
SET
  left_at = MAX(new.updated_at, COALESCE(joined_at, 0))
WHERE
  ticket_id = new.id
  AND kind = 'chantier'
  AND left_at IS NULL;

INSERT INTO
  ticket_stays (ticket_id, kind, group_id, joined_at)
SELECT
  new.id,
  'chantier',
  new.chantier_id,
  (
    SELECT
      new.updated_at
    FROM
      scope_records
    WHERE
      kind = 'chantier'
      AND group_id = new.chantier_id
      AND started_at < new.updated_at
  )
WHERE
  new.chantier_id IS NOT NULL
  AND new.deleted_at IS NULL;

END;
