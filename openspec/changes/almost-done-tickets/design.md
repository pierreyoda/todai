# Design

## Decisions

1. The user can select the statuses, because each Notion database has its own statuses.
2. "STABLE" and "PREPROD" are almost done at first. "PREPROD CHECK" is too, and "PREPROD KO" is not.
3. The selection is for the workspace and is not shared. The teammates get the same first selection.

## State of a ticket

todai uses the first line that applies:

| Condition                                          | State       | Part of the bar          |
| -------------------------------------------------- | ----------- | ------------------------ |
| The ticket is complete                             | Completed   | The color                |
| The ticket is synced and its status is almost done | Almost done | The same color, softer   |
| The ticket is started                              | In progress | Stripes                  |
| Other tickets                                      | To do       | The background           |

Each ticket is in one part only.

## Storage

The table `notion_ticket_statuses` gets the column `almost_done`. It has the IDs of the statuses in JSON.
`NULL` means the first selection: the statuses with one of the three names, in uppercase or in lowercase.
If the user selects exactly these statuses again, todai stores `NULL`.
An empty list means that no status is almost done.

## Numbers

todai finds the status of a ticket in the last values that Notion gave for its page.
These values have the name of the status, not its ID. The list and the sort already use this name.
A change of a name in Notion causes a full check, and the values then have the new name.
A ticket from a teammate has no values until this workspace reads its page. It is in progress until then.
