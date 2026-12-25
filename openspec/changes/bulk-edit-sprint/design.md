# Design

This change extends `bulk-edit-notion`. The rules of that change stay, if this file does not change them.

## Decisions

| Subject                         | Decision                                                                          |
| ------------------------------- | --------------------------------------------------------------------------------- |
| Bar                             | Two rows, one for each value. Selected by the user                                |
| Pages                           | The page of a chantier only                                                       |
| Ticket in more than one sprint  | The ended sprints stay. The new sprint replaces the current one and the next ones |
| Available sprints               | The previous sprint, the sprints that did not end, then "None". All from Notion   |
| Sprint that todai does not have | It stays on the ticket                                                            |
| Two values for one ticket       | One request changes the two values together                                       |
| Sprint that changed in Notion   | todai does not change this ticket, and lists it, as for the status                |
| Ticket that can leave todai     | The window gives the number. The user decides                                     |
| Settings                        | None                                                                              |

## Bar

| Part       | Content                                                         |
| ---------- | --------------------------------------------------------------- |
| First row  | The name of the status column, and the statuses of the settings |
| Second row | "Sprint", the available sprints, and "None"                     |
| End        | The number of tickets and "Clear", then "Review…" below them    |

- A second click on a selected button removes this choice. A row without a choice changes nothing.
- "Review…" is available when one row or more has a choice.
- The previous sprint is the last sprint that ended. It has the text "previous".
- The current sprint has the text "current", and the first sprint after it has the text "next".
- Each row that does not fit in the bar becomes a menu. The menu of the sprints also shows their dates.
- Without a status in the settings, the first row shows "Choose the statuses…". The second row stays available.
- The page keeps a space of the height of the bar at the end of the list. The bar thus does not hide the last ticket.

The second row is available if all these conditions are true:

1. The page is the page of a chantier.
2. The workspace has a sprint database, and one sprint or more from Notion.
3. The ticket database has one column only that relates the tickets to the sprints.

With two such columns, todai cannot know which one to write. The bar then has only its first row.
The command `get_sprint_column` finds this column. It uses the columns that todai keeps for one hour, or asks Notion.

## New sprints of a ticket

In Notion, a ticket can have more than one sprint. A write replaces all the sprints of a ticket.
Thus, todai calculates the full list from the page that it reads immediately before the write:

1. It keeps the sprints that ended, except for the selected sprint.
2. It keeps the sprints that todai does not have. todai does not know their dates.
3. It removes the other sprints.
4. It adds the selected sprint, except for "None".

| Sprints in Notion | Choice    | New sprints |
| ----------------- | --------- | ----------- |
| 41 (ended), 42    | Sprint 43 | 41, 43      |
| 42, 43            | Sprint 43 | 43          |
| None              | Sprint 43 | 43          |
| 41 (ended), 42    | None      | 41          |
| 41 (ended)        | None      | No change   |
| 41 (ended), 42    | Sprint 41 | 41          |
| 42                | Sprint 41 | 41          |
| 41 (ended)        | Sprint 41 | No change   |

- "Ended" uses the dates of the sprints in todai and the date of the computer.
- If the column accepts one page only, todai writes the selected sprint only. The window then tells that the ended sprints go.
- Notion gives the first 25 sprints of a page. If a ticket has more, todai does not change it. A write could remove the others.
- Notion keeps the two sides of a relation equal. The list of tickets on the page of each sprint thus changes too.

## Window

For a sprint, the window needs data that the page does not have. The Rust command `preview_sprint_change` gives this data.
It gets the IDs of the tickets and the ID of the sprint, or none. It uses the last refresh, and sends no request to Notion.

For each ticket, the command gives:

- the sprints of the page that todai has and that ended, without the selected sprint;
- the sprints of the page that todai has and that did not end, and the selected sprint if the page has it;
- if the ticket can leave todai.

The interface calculates the sprints after the change from these two lists. The change itself uses the page in Notion.

The last refresh already stores the pages related to each ticket. The command compares them with the sprints of todai.

A ticket is in "to change" if one of its values changes. Its line shows only the values that change.
A ticket is in "left as is" if it already has all the selected values.
If the names of the sprints start with the same text, the line shows this text one time: "Sprint 41 + 42".
If one value has no known data, the window lists the ticket apart, and todai does not change it.

### Tickets that can leave todai

A synced ticket stays in todai while its page is in a synced chantier or in a synced sprint.
On the page of an added chantier, all the tickets come from a synced sprint. Their new sprint can thus take them out of todai.

| New sprint                               | Chantier not synced, and no other synced sprint |
| ---------------------------------------- | ----------------------------------------------- |
| Synced, and its teams include the ticket | The ticket stays                                |
| Synced, but its teams do not include it  | The ticket leaves todai                         |
| Not synced                               | The ticket leaves todai                         |
| None                                     | The ticket leaves todai                         |

An ended sprint that is synced counts as a different synced sprint, because the ticket keeps it.
If todai does not know the teams of a ticket, it counts this ticket too. The text is thus "can leave".

- The window tells: "3 tickets can leave todai: the tickets of Sprint 45 aren't synced".
- The rules of `notion-tickets` apply to these tickets. todai keeps the tickets that the user changed, as regular tickets.
- todai does not start the synchronization of the new sprint. This operation needs the selection of the teams.

## Change of a ticket

The command `change_notion_ticket` replaces `set_notion_option`. It gets the ID of the ticket and one or two changes:

| Change | Content                                                                             |
| ------ | ----------------------------------------------------------------------------------- |
| Status | The column, the status that the window showed, and the new status                   |
| Sprint | The sprints that the window showed, without the ended ones, and the new one or none |

The command does these steps:

1. It checks the status as before. It checks that the new sprint comes from Notion and is not deleted.
   It refuses a sprint that ended, except for the previous sprint.
2. It reads the page in Notion.
3. It compares each value with the two known values:
   - If the value is already the new one, todai does not write it.
   - If the value is the one that the window showed, todai writes it.
   - If the value is different, todai changes nothing on this ticket. The result is "changed".
4. It sends one `PATCH /v1/pages/{id}` with the values to write.
5. It stores the answer of Notion as a refresh does. Then it gives the selected sprint to the ticket in todai.

- One request changes the two values together. A ticket thus never has only one of them because of a failure.
- For the sprints, the comparison ignores the sprints that todai does not have, and the ended sprints that stay.
- The number of requests stays two for each ticket.
- If Notion refuses the write, todai reads the page of the new sprint. It can thus tell a deleted sprint from a missing
  permission.
- `Request::SetOption` in `src-tauri/src/notion/client.rs` becomes a request that sets an option, a list of sprints, or the two.
  It cannot change a different column.

### Sprint in todai after the change

The rules of `notion-sprint-tickets` can give a different sprint from the one that the user selected.
For example, they send a ticket back to an ended sprint if its new sprint is not synced.
Thus, the command gives the selected sprint to the ticket, or none, after the write.
The next refreshes keep this sprint. They see a synced sprint that agrees with Notion, or a choice of the user.

## Results

The results of `bulk-edit-notion` stay. The result "changed" gives the current status or the current sprints.
There is one new result:

| Result           | Cause                               | Retry |
| ---------------- | ----------------------------------- | ----- |
| Too many sprints | The ticket has more than 25 sprints | No    |

If Notion does not have the sprint anymore, the result is "missing", as for a status.

## Tests

- The Rust tests use a simulated Notion. They cover each line of the tables in this file.
- One test does a refresh after a change, and checks that the ticket keeps the selected sprint.
- The interface tests use a simulated backend, in two browser engines.
- One change on one real ticket needs the approval of the user.

## Alternatives

- **One row with a switch between the status and the sprint.** It hides one of the two choices.
- **Two menus in one row.** Each choice needs one more click.
- **Cards for the sprints.** The bar becomes too high, and hides too many tickets.
- **Replace all the sprints.** The ended sprints would lose their tickets in Notion, and their history.
- **Add the sprint and keep the others.** The ticket would stay in the current sprint.
- **Two requests, one for each value.** A failure between them would leave a ticket with only one change.
- **Only the synced sprints in the bar.** The user could not plan the sprints that start later.
