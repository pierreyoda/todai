-- `UPDATE OF` tells which columns an update sets, not which ones it changes: e.g. moving a ticket also sets its title, to
-- the same one. Finding its row in the index reads all of them, as `ticket_id` isn't indexed.
DROP TRIGGER tickets_search_update;

CREATE TRIGGER tickets_search_update AFTER
UPDATE OF title,
description ON tickets WHEN old.title IS NOT new.title
OR old.description IS NOT new.description BEGIN
UPDATE tickets_search
SET
  title = new.title,
  description = COALESCE(new.description, '')
WHERE
  ticket_id = new.id;

END;
