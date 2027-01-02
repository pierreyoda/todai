# Bulk edit of the tickets in Notion

Status: approved.

## Why

At the end of a sprint, many tickets get the same new status in Notion. The user changes them one at a time.
The user already sees these tickets together in todai, on the page of a sprint or of a chantier.

## What changes

- On these two pages, a square checkbox selects a synced ticket. It appears when the user points at the ticket.
- The mark that completes a ticket becomes round in all the lists. Thus, the two controls look different.
- A floating bar appears at the bottom of the list while tickets are selected. It sets a new status.
- A window shows all the changes before todai writes them. The user confirms them there.
- The settings of the integrations let the user select the column and the statuses for the bulk edit.

## Change of an earlier decision

Until now, todai never writes to Notion. The user refused it for the statuses of the chantiers.
With this change, todai writes one column of the synced tickets, and only after a confirmation.
All the other data in Notion stays read-only: the chantiers, the sprints, and the other columns of the tickets.

## Impact

- The workspace gets the migration `2026-12-24_01-bulk_edit/up.sql`. The older migrations do not change.
- The files of the team do not change. The settings of the bulk edit stay in the workspace.
- The Notion token of the user must have the permission to update pages. todai cannot check it before the first change.
- A status that completes the tickets in Notion also completes them in todai.

## Capabilities

- `notion-bulk-edit`: the selection, the bar, the confirmation, the changes in Notion, and the settings.
- `notion-tickets`, `notion-sprint-tickets`, and `notion-sprints`: the exception to their "no change in Notion" rules.

## Out of scope

- The selection on the board. It can come later with the same bar.
- The bulk edit of other values, for example the people or the sprint.
- The bulk edit of the tickets that are only in todai.
- A button that reverses the changes.
