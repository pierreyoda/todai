# Design: command palette

## Decisions

The user made the first four decisions. The other decisions are part of this proposal.

| Subject                  | Decision                                                             |
| ------------------------ | -------------------------------------------------------------------- |
| Layout                   | One list, without a preview                                          |
| Actions                  | Create a ticket, refresh from Notion, change the workspace or theme  |
| Enter on a ticket        | Its window, above the current page. Command and Enter show its list  |
| Shortcut                 | Command and P. On other systems than macOS, Control and P            |
| Search                   | In Rust for the tickets and the notes, in the page for the others    |
| Migration                | None                                                                 |
| Search of the calendar   | No change                                                            |
| Last items               | On this computer, for each workspace, with the IDs only              |
| Person                   | Highlighted in Team View. The pressed people do not change           |
| Ticket hidden by filters | A message with a button. The palette never changes the filters alone |

## Terms

| Term             | Meaning                                                           |
| ---------------- | ----------------------------------------------------------------- |
| Result           | One row of the palette: an item, a page, or an action             |
| Group            | The results of one type, with a title                             |
| Selected         | The state of the result that Enter opens                          |
| Notion ID        | The value of the ID column of a Notion page, for example `TOD-31` |
| List of a ticket | The page that shows the ticket, for example its sprint            |

## Look

The palette is a window of 560 pixels, near the top of the application. Its three parts are:

1. the search field, which always keeps the focus;
2. the results in groups, which scroll;
3. the keys: Enter, Command and Enter, and Escape.

A row has an icon, a name with the words that agree marked, and a detail at its end.

| Group     | Detail of a row                                        | Limit |
| --------- | ------------------------------------------------------ | ----- |
| Tickets   | The Notion ID, then the person or the sprint           | 8     |
| Chantiers | The percentage that is completed                       | 4     |
| Sprints   | Its dates, or "Current sprint"                         | 4     |
| Notes     | The day                                                | 4     |
| People    | Nothing                                                | 4     |
| Pages     | "Settings" for a settings page                         | 4     |
| Actions   | The effect, for example "Today" for the created ticket | 5     |

A completed ticket has a check mark and a muted name. A cancelled ticket has its own mark, and not the check mark.
Before a search, the group "Recent" has 5 rows, and the group "Pages" has all the pages.

## Order of the groups

The order is the order of the table. There are two exceptions:

1. If the text is the Notion ID of a ticket, the group "Tickets" is always first.
2. If the name of a different item starts with the text, its group goes before "Tickets".

Exception 2 is for the chantiers, the sprints, the people, and the pages. It is not for the actions. Thus, Enter never starts an action by accident before an item.
If two or more groups move, they keep their order. The palette selects the first row of the first group.
The action that creates a ticket is always the last row.

## Search

### Tickets and notes

The new command `search_palette` reads `tickets_search` and `notes_search`, the indexes of the calendar.
It uses the query of `search_calendar`, thus the two searches find the same tickets for the same words.
It returns each ticket in full, as the lists do. Thus, a row needs no second read.

The order of the tickets is:

1. the tickets with the Notion ID;
2. the tickets that are not complete and not cancelled;
3. the completed and cancelled tickets.

In parts 2 and 3, the best results of the index are first, as in the calendar.
The command applies this order before its limit. If not, old tickets can remove the current ones from the 8 rows.
A cancelled ticket has a status that the setting "Cancelled" contains, as in `cancelled-tickets`.
The command also tells if there are more tickets than the limit.

### Notion ID

The content of a Notion page is in `ticket_links.snapshot`, with its prefix and its number in `uniqueId`.
The command compares them only when the text has the format of an ID: a number, or a prefix, a hyphen, and a number.
The comparison ignores uppercase and needs the full number. If not, "3" shows too many tickets.
A ticket can have links to more than one page. The ID of each page finds it.

The command reads the content of all the links for this comparison, because there is no index.
With 5,000 tickets and 1,000 notes, the slowest search takes 18 milliseconds in a development build.
Thus, there is no index for the IDs, and no migration.

### Other items

The chantiers, the sprints, the people, the workspaces, and the pages are already in the memory of the application.
There are few of them, thus the page searches them. It uses the same rule: each typed word is the start of a word.
The completed chantiers and the past sprints are after the others. The people are the team persons of `people-in-team`.

### Results that arrive late

The palette keeps the previous results until the new ones arrive. Each result belongs to one text.
If these results are not there, Enter waits for them, and then opens the first one.
If the user already moved to a visible result with the arrow keys, Enter opens this result immediately.

## Open a ticket

The palette uses `TicketWindow`, which reads a ticket by its ID. The shell shows it, not the page.
Thus, it operates on all the pages, and also on the settings pages.
The palette closes first. The focus then goes to the window, and at the end to its position before the palette.

### In its list

todai uses the first line that applies. It ignores a deleted sprint and a deleted chantier.

| Ticket                           | Page                           |
| -------------------------------- | ------------------------------ |
| With a sprint                    | The sprint                     |
| With a chantier                  | The chantier                   |
| With the current day             | "Today"                        |
| With a day in a later month      | None: the window of the ticket |
| With a different day             | The calendar, on this day      |
| Incomplete, without these values | "Backlog"                      |
| Complete, without these values   | None: the window of the ticket |

The calendar does not show the months after the current one. Thus, it cannot show a ticket of a later month.
For a different day, the calendar opens the month of this day.

The application keeps the ticket to show and its page. The page reads it one time, when its tickets are there.
A note can delay the change of page to save its text. Thus, the palette gives the ticket only when the page is open.
A list shows 50 tickets at first. The page shows more tickets, up to this one. A list does this also for its completed tickets.
Then it scrolls to the ticket, puts the focus on it, and highlights it for a short time.
The page operates in the same way as a list and as a board.

The pressed people, the tags, the assignee, and the search of the page can hide the ticket.
Then a message tells it, with the button "Show it".
The button removes the filters of this page. The palette does not remove them alone, because the application keeps some of them.
A hidden status can also hide the ticket. Then the button is "Configure", as above the list, and opens the statuses.

## Open a person

Team View has no filter by person. Thus, the palette highlights the person in the current tab:

- "Recap": the page scrolls to the column of the person and highlights it for a short time.
- "Constellation": the person has the same highlight as after a click.

The Constellation draws 12 people at most. For the other people, Team View opens "Recap".

## Actions

| Action              | Shown when                                    | Effect                                        |
| ------------------- | --------------------------------------------- | --------------------------------------------- |
| Create the ticket   | There is a text                               | A ticket on the current day, as on "Today"    |
| Refresh from Notion | The workspace has a connection and a database | The sprints with their tickets, the chantiers |
| Open a workspace    | There is a different workspace                | The same change as from the side panel        |
| Use a theme         | It is not the current choice                  | The same change as in "Appearance"            |

Before a search, the palette does not show the actions. The user finds them by their name.

The refresh does not read the synced tickets of all the chantiers, because each chantier needs its own requests.
It reads only those of the chantier on the screen. The other chantiers continue to refresh when the user opens them.
The palette closes immediately, because a refresh can continue for some seconds. A message gives its result.

A pasted link to GitHub or to Notion is a usual text here. Only the field of the lists changes it into a ticket.

## Last items

The application adds an item when its window or its page opens, from the palette or not.
It keeps 20 items for each workspace in the local storage, with their type and their ID only.
The names come from the workspace when the palette opens. Thus, a new title is correct, and a deleted item is not shown.
20 items are sufficient to show 5 items, also after some deletions.

## Components

- `CommandPalette` is a new shared component. It receives the groups and the text, and it knows no domain.
- It uses a modal `<dialog>` without a title bar. Its name is only for screen readers.
- `Combobox` gives the keys and the attributes, as for `FieldCombobox`. In the palette, one result is always selected.
- The groups are `role="group"` in the list.
- `shortcut` gives the shortcut. It already does nothing behind a window.
- Command and P usually print a page. The shell stops this in all cases, also behind a window.
- The shell assembles the results in `src/lib/shell/palette/`, because it can use all the domains.
- `ActiveWorkspaceGuard` does not contain the palette. Thus, the palette operates without an available workspace.

## Risks

| Risk                                                  | Answer                                                               |
| ----------------------------------------------------- | -------------------------------------------------------------------- |
| The comparison of the Notion IDs is slow              | The measurement of step 1 stays in the tests                         |
| The user wants to print a page                        | todai has no print function, thus the shortcut replaces nothing      |
| The page to show changes its tickets during a refresh | The page looks for the ticket one time only, then forgets it         |
| Two windows are open at the same time                 | The palette does not open above a window, and closes before a ticket |
