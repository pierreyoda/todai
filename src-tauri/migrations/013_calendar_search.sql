-- Full-text indexes of the todos (title and description) and of the notes, for the calendar's search. Case and accents
-- are ignored: "evenement" finds "Événement".
--
-- Each keeps its own copy of the text, keyed by its row's ID, rather than reading it from `todos` or `notes` (an
-- "external content" table, keyed by their rowids): their primary keys are text, so their rowids can change with a
-- VACUUM (e.g. the backups' `VACUUM INTO`), which would point such an index at the wrong rows.
--
-- Deleted todos stay indexed, as their rows are kept: the search leaves them out, and finds them again once restored.
CREATE VIRTUAL TABLE todos_search USING fts5 (
  todo_id UNINDEXED,
  title,
  description,
  tokenize = 'unicode61 remove_diacritics 2'
);

INSERT INTO
  todos_search (todo_id, title, description)
SELECT
  id,
  title,
  COALESCE(description, '')
FROM
  todos;

CREATE TRIGGER todos_search_insert AFTER INSERT ON todos BEGIN
INSERT INTO
  todos_search (todo_id, title, description)
VALUES
  (new.id, new.title, COALESCE(new.description, ''));

END;

-- Only when what's indexed changes, not e.g. when a todo is completed or reordered
CREATE TRIGGER todos_search_update AFTER
UPDATE OF title,
description ON todos BEGIN
UPDATE todos_search
SET
  title = new.title,
  description = COALESCE(new.description, '')
WHERE
  todo_id = new.id;

END;

CREATE TRIGGER todos_search_delete AFTER DELETE ON todos BEGIN
DELETE FROM todos_search
WHERE
  todo_id = old.id;

END;

CREATE VIRTUAL TABLE notes_search USING fts5 (
  day UNINDEXED,
  content,
  tokenize = 'unicode61 remove_diacritics 2'
);

INSERT INTO
  notes_search (day, content)
SELECT
  day,
  content
FROM
  notes;

CREATE TRIGGER notes_search_insert AFTER INSERT ON notes BEGIN
INSERT INTO
  notes_search (day, content)
VALUES
  (new.day, new.content);

END;

CREATE TRIGGER notes_search_update AFTER
UPDATE OF content ON notes BEGIN
UPDATE notes_search
SET
  content = new.content
WHERE
  day = new.day;

END;

CREATE TRIGGER notes_search_delete AFTER DELETE ON notes BEGIN
DELETE FROM notes_search
WHERE
  day = old.day;

END;
