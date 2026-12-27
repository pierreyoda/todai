# Teams of a synced sprint

Status: approved. The user made the three decisions at the start of `design.md`.

## Why

A sprint in Notion has the tickets of all the development teams. One sprint can have more than 500 tickets.
A user works with one or two teams. The tickets of the other teams hide the useful ones.

## What changes

- Before the synchronization of a sprint starts, a window asks for one or more teams.
- todai gets only the tickets of these teams and the tickets of the user.
- The user can also select the tickets without a team.
- The sprint keeps its teams. The next push shares them, and each teammate gets the same tickets.
- The window of the next sprint starts with the same teams.
- The page of a synced sprint shows its teams. The user can change them.
- todai never writes to Notion.

## Impact

- The file of a sprint can have two new fields, `teams` and `teamPeople`. A file without them does not change.
- A teammate with an older todai cannot read a sprint file with a new field. They must update todai first.
- `formatVersion` does not change, because the current files stay valid.
- The workspace gets the migration `2026-12-23_03-sprint_teams/up.sql`. The older migrations do not change.
- The sprints that are already synced keep all their tickets until a user selects teams.
- The integration of todai in Notion must have access to the database of the teams.

## Capabilities

- `notion-sprint-tickets`: the selection of the teams, the tickets of a sprint, and the change of the teams.
- `team-files`: the new fields of a sprint.
- `team-sync`: the merge of the new fields.

## Out of scope

- The teams for the synchronization of a chantier.
- A team column that is a select. Only a relation to a database of teams operates.
- A filter by team in the pages of todai.
