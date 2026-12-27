# Actions on a ticket in the command palette

Status: proposed.

## Why

The change `command-palette` gave todai a palette that finds the tickets of all the days.
The user can open a ticket or show it in its list. For all the other actions, the user must first open the ticket or find its row.

For example, to complete a ticket, the user opens its window, selects the checkbox, and closes the window.
The current specification says that these actions are out of scope. This change adds them.

This change replaces the specification `add-command-palette` of `pierreyoda/2tech2orga`.
The palette of `command-palette` already does the other parts of that specification.

## What changes

- Command and K show the actions of the selected ticket, in the palette. On other systems than macOS, the keys are Control and K.
- The actions are the usual ones of the menu of a ticket: complete, urgent, plan, sprint, chantier, person, and delete.
- A setting hides the completed and cancelled tickets in the results. They are hidden by default.

## Impact

- There is no migration. `search_palette` gets one parameter.
- The menu of a ticket and the palette use the same mutations. Thus, they have the same messages and the same undo.
- `CommandPalette` of the design system gets a second level.

## Capabilities

- `command-palette`: the actions of a ticket, and the completed tickets.

## Out of scope

- Actions on more than one ticket.
- The estimate, the tags, and the links of a ticket. They need more than one step, and the window of the ticket has them.
- Changes of the status in Notion. The bulk edit does them.
- New shortcuts for each action.
