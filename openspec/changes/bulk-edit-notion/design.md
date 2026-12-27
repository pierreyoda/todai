# Design

## Decisions

| Subject                       | Decision                                                                    |
| ----------------------------- | --------------------------------------------------------------------------- |
| Position of the bar           | It floats at the bottom of the list. Selected by the user                   |
| Status that changed in Notion | todai does not change this ticket, and lists it                             |
| Columns                       | Each Status or Select column. The status column of the tickets is the first |
| Statuses at first             | None. The user selects them in the settings                                 |
| Settings                      | For this workspace, not shared with the team                                |
| Views                         | The lists of a sprint and of a chantier. Not the board                      |
| Number of tickets             | 100 at most in one bulk edit                                                |

## Two controls on a ticket

| Control   | Shape             | Function                                                        |
| --------- | ----------------- | --------------------------------------------------------------- |
| Selection | A square, in pink | Selects a synced ticket for the bulk edit                       |
| Progress  | A circle          | Completes a ticket of todai. Shows the state of a synced ticket |

The circle replaces the square in all the lists, on the board, and in the calendar.
A ticket thus looks the same on each page. The function of this control does not change.

The square is on the left of the circle. All the lines keep the space for it, so that the titles stay aligned.
The drag handle stays on the left of the square.
`Selection` in `src/lib/shared/utils/selection.svelte.ts` already has the range, "Select all", and "Clear".

## Tickets that the user can select

A ticket has a selection checkbox if it is synced and if the workspace has a connection to Notion.
Only the tickets that the list shows can be in the selection. A filter that hides a ticket also removes it from the count.
"Select all" does not select the tickets behind "Show more". The user must see each ticket before a change.

## Settings

The migration `2026-12-24-01-bulk_edit/up.sql` adds this table:

| Column           | Content                                       |
| ---------------- | --------------------------------------------- |
| `data_source_id` | The database of the tickets. Primary key      |
| `setup`          | The column and the selected statuses, in JSON |

The JSON has the ID and the name of the column. It also has the ID, the name, and the color of each status.

todai keeps the settings of a database when the workspace uses a different one.
The window of the settings reads the columns in Notion. It thus shows the new columns and the new statuses.
todai uses the IDs. A new name in Notion does not break the settings.

## Confirmation

The window opens when the user selects "Review…". For each ticket, it must show the current status.

- todai already has the values of all the Status and Select columns, from the last refresh of each ticket.
- The window thus opens immediately, without a request to Notion.
- A ticket can have no known value, for example when the column is new. The window lists it, and todai does not write it.

The window has these groups:

1. The tickets to change, with the old status and the new status.
2. The tickets that already have the new status. todai does not write them.
3. The tickets without a known value. todai does not write them.

The window also gives this information:

- the people of each ticket in Notion, when it has people other than the user;
- the number of tickets that become complete or incomplete in todai.

## Change of a ticket

The page asks for one ticket at a time, with the command `set_notion_option`. The command does these steps:

1. It checks that the settings have the column and the new status, and that the ticket is synced.
2. It reads the page in Notion.
3. If the status is not the one that the window showed, it stops. The result is "changed".
4. It sends `PATCH /v1/pages/{id}` with this column only. It gives the ID of the status, not its name.
5. It stores the answer of Notion in the workspace, as a refresh does.

An ID cannot create a new status in Notion. A name can do that in a Select column.
Notion has no documented condition for a change. A change by a teammate between the steps 2 and 4 can thus be lost.
This time is less than one second in most cases.

The command uses the lock of the refreshes for one ticket only. A refresh can thus occur between two tickets.
`Request` in `src-tauri/src/notion/client.rs` gets one new kind, which can only set an option of a column.

## Results

| Result    | Cause                                                   | Retry              |
| --------- | ------------------------------------------------------- | ------------------ |
| Updated   | Notion has the new status                               | No                 |
| Unchanged | The ticket already had the new status in Notion         | No                 |
| Changed   | The status changed in Notion after the window showed it | After a new review |
| Refused   | The token cannot change the page, or the page is gone   | Yes                |
| Unknown   | The connection stopped during the change                | Yes                |

For an unknown result, a retry is safe. It reads the page first, and an updated ticket is then "unchanged".

If Notion refuses the token, todai stops and tells the user to connect again.
If two consecutive tickets have a problem with the connection, the permissions, or the status, todai stops. The other tickets stay "not done".
If Notion asks todai to wait, the window shows the time, and todai continues after it.

## Duration

Each ticket needs two requests. Notion permits 180 requests in one minute, or 600 with the larger plans.
100 tickets thus take approximately one minute, or more with a small plan.
The window shows the progress and a "Stop" button. The list then keeps only the tickets without the new status selected.
A page that closes during the changes also stops them, after the current ticket. "Stop" does not reverse the changes that are done.

## Tests

- The Rust tests use a simulated Notion. No test changes the real Notion.
- The interface tests use a simulated backend, in two browser engines.
- One change on one real ticket needs the approval of the user. It also shows who Notion gives as the author.

## Alternatives

- **A bar at the full width of the page.** It always hides the bottom of the list.
- **A bar above the list.** It takes the position of "Select all", and it is far from the last tickets.
- **Replace the changes of a teammate.** The user would not see that a status changed after the review.
- **One command for all the tickets.** The progress and "Stop" would need messages between Rust and the page.
- **Share the settings with the team.** The files of the team would change for a personal preference.
