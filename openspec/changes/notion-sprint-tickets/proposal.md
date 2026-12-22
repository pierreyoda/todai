# Synchronize the tickets of a sprint from Notion

Status: in review. The user made the six decisions at the start of `design.md`.

## Why

A sprint from Notion shows its name and its days in todai, but not its tickets.
todai has only the tickets of the synced chantiers. The other tickets of the sprint are missing.
Thus, the user must open Notion to see the full sprint and its progress.

## What changes

- The page of a linked sprint gets a switch: "Sync tickets from Notion".
- When the switch is on, all the Notion tickets of the sprint are in todai, for all the people.
- Notion decides the sprint of these tickets. A ticket that moves in Notion also moves in todai.
- todai adds the chantiers of these tickets that it does not have. They stay in a separate section.
- The page of a sprint gets a filter for the tickets of the user.
- It also gets a sort by title or by status.
- When a sprint ends, its tickets stay. todai offers to synchronize the next sprint.
- todai never writes to Notion.

## Impact

- The file of a sprint gets the field `syncTickets`. The file of a chantier gets the field `fromSprint`.
- A new field needs a new `formatVersion`, unless no team uses the current version.
- A synced ticket can now belong to a synced chantier, to a synced sprint, or to both. The rules of `notion-tickets` change.
- The titles of all the tickets of the sprint go to the team folder. Each person with access to the repository can read them.
- A workspace can get some thousands of tickets each year. Step 6 of `tasks.md` measures the result.
- The current workspaces open without a change to their tickets.

## Capabilities

- `notion-sprint-tickets`: the switch, the sprint of a ticket, the added chantiers, the checks, and the stop.
- `notion-tickets`: the tickets that leave a chantier, the stop, and the sort.
- `notion-sprints`: the offer to move tickets.
- `notion-chantiers`: the list of the chantiers, and the suggestions.
- `ticket-planning`: the end of a sprint.
- `team-files`: the new fields.
- `team-sync`: the merge of the sprint and of the chantier of a synced ticket.

## Out of scope

- Changes to Notion from todai.
- More than one sprint for a ticket in todai.
- A synchronization that starts without the user when a new sprint arrives.
- The removal of old tickets from the workspace. The user wants to keep them all.
- A synchronization of only the tickets of the user.
- A synchronization while the application shows none of these tickets.
