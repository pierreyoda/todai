# Design: actions on a ticket in the command palette

## Decisions

| Subject                         | Decision                                                              |
| ------------------------------- | --------------------------------------------------------------------- |
| Shortcut of the actions         | Command and K on the selected ticket. On other systems, Control and K |
| Place of the actions            | A second level of the same palette                                    |
| Source of the actions           | The mutations of the menu of a ticket                                 |
| Completed and cancelled tickets | Hidden by default. The user can show them                             |

## Keys

Enter opens the ticket, and Command and Enter show it in its list. These keys do not change.

| Key                          | Results                                  | Actions of a ticket        |
| ---------------------------- | ---------------------------------------- | -------------------------- |
| Command and K                | Shows the actions of the selected ticket | Goes back to the results   |
| Enter                        | Opens the ticket                         | Starts the selected action |
| Escape                       | Closes the palette                       | Goes back to the results   |
| Backspace in the empty field | Nothing                                  | Goes back to the results   |

- The last part of the palette shows the key when a ticket is selected.
- The row of a ticket has a button for the pointer. It shows the same actions.
- When the user goes back, the palette has the same text and the same selected row.
- In the second level, the field filters the actions. The title of the ticket stays visible.
- Outside the palette, Command and K do nothing.

_Alternative:_ the right arrow. We reject it, because this key moves the cursor in the field.

## Actions

| Action                        | Shown when                    | Effect                               |
| ----------------------------- | ----------------------------- | ------------------------------------ |
| Complete, or reopen           | Always                        | As the checkbox of the ticket        |
| Mark as urgent, or not urgent | The ticket is not completed   | As in the menu                       |
| Move to today, or to tomorrow | The ticket is not on this day | As in the menu                       |
| Move to a day                 | Always                        | Opens the date picker                |
| Remove from its day           | The ticket has a day          | As in the menu                       |
| Sprint                        | There is a sprint             | Shows the sprints as a third level   |
| Chantier                      | There is a chantier           | Shows the chantiers as a third level |
| Assign to                     | The workspace has a team      | Shows the members as a third level   |
| Delete                        | Always                        | As in the menu                       |

- The menu can refuse an action for a ticket that comes from Notion, for example its sprint. The palette then shows the same reason.
- The rules that say if an action is available move from `TicketDropdownMenu.svelte` to `src/lib/domains/tickets/model/`.
  The menu and the palette use them. Thus, they cannot be different.

After an action, the palette closes. The message of the mutation tells the result, with its undo if it has one.
If an action has no message today and the ticket is not visible, the palette asks for one, for example "Completed “Fix the export”".
If an action fails, the palette stays open and shows the error.

## Completed and cancelled tickets

`command-palette` shows these tickets after the others. Usually, the user looks for a ticket that is not completed.

- By default, the results do not contain them. A row gives their number and shows them for this search only.
- The action "Show the completed tickets in the search" changes the choice. The local storage of this computer keeps it.
- If the text is a Notion ID, the palette always shows the ticket. The user asks for this ticket exactly.
- `search_palette` receives the choice, because it applies the limit of 8 tickets. It also returns the number of the hidden tickets.
- The search of the calendar does not change.

## Risks

| Risk                                      | Answer                                          |
| ----------------------------------------- | ----------------------------------------------- |
| The user deletes a ticket by accident     | "Delete" is the last action, and it has an undo |
| The menu and the palette become different | The common rules are in the model, with tests   |
| A user does not find a completed ticket   | The row with the number of the hidden tickets   |

## Open question

- **Do we hide the completed tickets by default?** `command-palette` shows them after the others, and this change hides them.
  Recommended: hide them, because the row with their number stays visible.
