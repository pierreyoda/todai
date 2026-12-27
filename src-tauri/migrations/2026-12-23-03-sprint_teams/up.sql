-- The teams whose tickets a synced sprint has: see `openspec/changes/sprint-teams/design.md`.
--
-- As in the file of the sprint, in JSON. `NULL` for all its tickets, as before there were teams.
ALTER TABLE sprints
ADD COLUMN teams TEXT;

-- The people, by Notion's ID, whose own tickets it has whatever their teams, in JSON. `NULL` for nobody.
ALTER TABLE sprints
ADD COLUMN team_people TEXT;

-- Both, when the tickets of the sprint were last read: they're all read again once they changed. Never shared.
ALTER TABLE sprint_ticket_checks
ADD COLUMN teams TEXT;

-- The pages of tickets that Notion has in a synced sprint, but that its teams leave out, as last read. Only for those with
-- a ticket here. Never shared.
CREATE TABLE
  sprint_outsiders (
    page_id TEXT NOT NULL,
    sprint_page_id TEXT NOT NULL,
    PRIMARY KEY (page_id, sprint_page_id)
  ) WITHOUT ROWID;
