# Bulk edit of the sprint of the tickets

Status: approved.

## Why

The user plans the tickets of a chantier in the next sprints. Today, the user opens each ticket in Notion to do this.
The page of a chantier already has a selection and a floating bar for the status. The same bar can set the sprint.

## What changes

- On the page of a chantier, the floating bar has two rows: the status and the sprint.
- The user can set the status, the sprint, or the two together.
- The window with the changes shows the old sprints and the new sprints of each ticket.
- The window tells which tickets can leave todai because of their new sprint.
- After the confirmation, todai writes the sprint in Notion, one ticket at a time.

## Change of an earlier decision

With `bulk-edit-notion`, todai writes one column of the synced tickets. With this change, it can also write their sprint.
The confirmation stays necessary. All the other data in Notion stays read-only.

## Impact

- The change needs no migration and no new setting. The files of the team do not change.
- The command `set_notion_option` becomes `change_notion_ticket`, because one request can now change two columns.
- The bar on the page of a sprint does not change.

## Capabilities

- `notion-bulk-edit`: the two rows of the bar, the sprints in the window, and the change of the sprints in Notion.
- `notion-tickets`, `notion-sprint-tickets`, and `notion-sprints`: the exception to their "no change in Notion" rules.

## Out of scope

- The sprint in the bar of the page of a sprint. It can come later with the same row.
- The change of the sprint of one ticket from its menu or its form.
- The creation of a sprint in Notion, and the start of its synchronization from the window.
- The tickets that are only in todai.
