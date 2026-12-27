# Team Recap

Status: proposed. The user made the four decisions at the start of `design.md`.

## Why

todai has the tickets of a full sprint, for all the people. But no screen shows who works on which chantier.
The page of a sprint shows one long list. The page of a chantier shows only its tickets.
Thus, the user must open Notion to see the work of each person in the team.

## What changes

- The side panel gets the page "Team Recap", below "Chantiers".
- The page shows one sprint at a time, with one column for each person of the team.
- It has three layouts: "By chantier", "By status", and "Grid".
- When the user selects a chantier, the page shows it in all the columns.
- The page "Settings › Team" gets the section "People in Team Recap". The user selects people of Notion there.
- The next push shares this selection with the team.
- The page is read-only. todai never writes to Notion.

## Impact

- The team folder gets the file `recap.json`, with the names and the Notion IDs of the selected people.
- Before this change, the team folder had no data about the people of Notion.
- The other files do not change. Thus, `formatVersion` does not change, and the current teams continue to operate.
- The workspace gets the migration `2026-12-23-02-team_recap/up.sql`. The older migrations do not change.
- The page sends no new type of request to Notion. It uses the checks of the synced sprints.
- The current pages do not change.

## Capabilities

- `team-recap`: the selection of the people, the page, its columns, and its layouts.
- `team-files`: the new file `recap.json`.
- `team-sync`: the merge of the selection.

## Out of scope

- A change of the person of a ticket from todai.
- A recap of more than one sprint, or of the tickets without a sprint.
- A total of the points or of the time for each person.
- An export of the recap, or a message to the team.
- People who have no ticket in todai.
- More than one group of people in a workspace.
