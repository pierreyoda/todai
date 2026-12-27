# Almost done tickets

Status: approved.

## Why

A ticket with the status "STABLE" or "PREPROD" in Notion has no more development work. It only waits for the production.
The progress bars show it like a ticket that a developer works on.
The bar of a sprint shows only the completed tickets.

## What changes

- The progress bars show the almost done tickets between the completed tickets and the tickets in progress.
- The bars of the sprints also show the tickets in progress, as the bars of the chantiers do.
- "STABLE", "PREPROD", and "PREPROD CHECK" are almost done at first.
- The window "Statuses of the tickets" lets the user select the statuses that are almost done.

## Impact

- The workspace gets the migration `2026-12-23_04-almost_done_statuses/up.sql`. The older migrations do not change.
- The files of the team do not change. The selection stays in the workspace, as the order of the statuses does.
- An almost done ticket is not complete, and it stays in the same column of the board.

## Capabilities

- `notion-tickets`: the almost done tickets and the selection of their statuses.

## Out of scope

- The bars and the totals of Team Recap by person and by status.
- The statuses that complete a ticket. The setup of the tickets has them.
