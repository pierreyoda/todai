# Cancelled tickets

Status: implemented, not merged into the specifications.

## Why

A ticket with the status "Annulation" in Notion has no more work, and it gives no result.
The progress bars show it as a completed ticket or as a ticket to do. The percentage is then incorrect.

## What changes

- The bars and the donuts show the cancelled tickets apart from the total, as dots that fade.
- The percentage and the number of tickets do not include the cancelled tickets.
- The Constellation shows them as hollow lights that go out on the lines.
- "Annulation" is cancelled at first.
- The window "Statuses of the tickets" gives one meaning to each status: almost done, cancelled, or none.

## Impact

- The workspace gets the migration `2026-12-25-01-cancelled_statuses/up.sql`. The older migrations do not change.
- The files of the team do not change. The selection stays in the workspace, as the almost done statuses do.
- todai does not change a ticket when its status becomes cancelled. The ticket stays in its column of the board.

## Capabilities

- `notion-tickets`: the cancelled tickets and the selection of their statuses.

## Out of scope

- A cancelled state for the tickets that do not come from Notion.
- The offers to move tickets from one sprint to another in Notion.
