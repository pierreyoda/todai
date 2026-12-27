-- When the user dismissed a chantier that a synced sprint added: it's out of their lists, and out of the pushes to the
-- team. Only here, not in the files of the team. NULL for the others.
ALTER TABLE chantiers
ADD COLUMN dismissed_at INTEGER;
