# Command palette

Status: proposed. The user selected the drawing "A, a single list" from two mockups.

## Why

The user can search all the tickets and all the notes only on the calendar page.
To open a chantier, a sprint, or a ticket, the user must first find the correct page.
A Notion ID, for example `TOD-31`, finds nothing in todai.

## What changes

- Command and P open a palette on each page. On other systems than macOS, the keys are Control and P.
- The side panel gets the row "Search", which opens the same palette.
- The palette finds tickets, chantiers, sprints, notes, people, and pages.
- A Notion ID finds its ticket.
- Enter opens the ticket in its window, above the current page.
- Command and Enter show the ticket in its sprint, in its chantier, or on its day.
- The palette also has four types of actions:
  - create a ticket;
  - refresh from Notion;
  - use a different workspace;
  - change the theme.
- Before the user types, the palette shows the last items that the user opened.

## Impact

- There is no migration. The search uses the indexes that the calendar uses.
- One new command reads the results. It changes nothing.
- The search of the calendar does not change.
- The palette sends a request to Notion only for the action "Refresh from Notion".
- This computer keeps the IDs of the last items. todai does not share them.
- The design system gets the component `CommandPalette`.

## Capabilities

- `command-palette`: the palette, its search, its actions, and the last items.

## Out of scope

- Actions on a ticket of the results, for example to complete it.
- A preview of the selected result.
- The pages of Notion that are not in the workspace.
- The notes of the teammates, because the index does not contain them.
- The dismissed chantiers, the tags, and the deleted tickets.
- A shortcut that operates when a different application is in front.
- A correction of typing errors.
