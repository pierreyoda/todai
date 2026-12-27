DROP TRIGGER tickets_search_update;

CREATE TRIGGER tickets_search_update AFTER
UPDATE OF title,
description ON tickets BEGIN
UPDATE tickets_search
SET
  title = new.title,
  description = COALESCE(new.description, '')
WHERE
  ticket_id = new.id;

END;
