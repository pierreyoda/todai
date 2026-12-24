## ADDED Requirements

### Requirement: Selection of tickets

The application SHALL let the user select synced tickets in the lists of a sprint and of a chantier.
The application SHALL show the selection checkbox as a square and the progress of a ticket as a circle.

#### Scenario: Ticket under the pointer

- WHEN the user points at a synced ticket, or moves the focus to its selection checkbox
- THEN the selection checkbox appears

#### Scenario: Selection in progress

- WHEN one ticket or more are selected
- THEN all the synced tickets of the list show their selection checkbox
- AND the selected tickets have a different background and border

#### Scenario: Range

- GIVEN the user selected a ticket
- WHEN the user selects a different ticket with the Shift key
- THEN the application selects all the synced tickets between them

#### Scenario: All the tickets

- WHEN the user selects "Select all"
- THEN the application selects the synced tickets that the list shows
- AND it does not select the tickets behind "Show more"

#### Scenario: Ticket that is only in todai

- WHEN a ticket is not synced
- THEN it has no selection checkbox, and its circle completes it

#### Scenario: Circle of a synced ticket

- WHEN the user selects the circle of a synced ticket
- THEN the ticket does not change and the application tells that its status comes from Notion

#### Scenario: Filter

- WHEN a search or a filter hides a selected ticket
- THEN this ticket is not in the bulk edit

#### Scenario: End of the selection

- WHEN the user presses Escape, selects "Clear", or opens a different page
- THEN no ticket is selected

#### Scenario: No connection to Notion

- WHEN the workspace has no connection to Notion
- THEN the lists have no selection checkbox

#### Scenario: Board

- WHEN the page shows the tickets as a board
- THEN the cards have no selection checkbox

### Requirement: Floating bar

The application SHALL show a floating bar at the bottom of the list while tickets are selected.

#### Scenario: Content

- WHEN tickets are selected
- THEN the bar shows their number, the name of the column, the available statuses, "Review…", and "Clear"

#### Scenario: Last ticket

- WHEN the user scrolls to the end of the list
- THEN the bar does not hide the last ticket

#### Scenario: Many statuses

- WHEN the statuses do not fit in the bar
- THEN the bar shows them in a menu

#### Scenario: No status in the settings

- WHEN the user did not select statuses in the settings
- THEN the bar shows a button that opens the settings of the bulk edit

#### Scenario: Too many tickets

- WHEN more than 100 tickets are selected
- THEN "Review…" is not available and the bar tells the limit

### Requirement: Confirmation

The application SHALL show the changes and wait for a confirmation before it changes data in Notion.

#### Scenario: Changes

- WHEN the user selects a status and "Review…"
- THEN a window shows each ticket to change, with its old status and its new status
- AND the button of the confirmation gives the number of changes

#### Scenario: Ticket with the new status

- WHEN a selected ticket already has the new status
- THEN the window lists it apart, and the application does not change it

#### Scenario: Ticket of other people

- WHEN a ticket to change has other people in Notion
- THEN the window shows their names

#### Scenario: Complete tickets

- WHEN the new status completes tickets, or makes them incomplete
- THEN the window gives the number of these tickets

#### Scenario: Column without known values

- GIVEN the last refresh of a ticket did not give its value in the column
- WHEN the window opens
- THEN the window lists this ticket apart, and the application does not change it

#### Scenario: Nothing to change

- WHEN all the selected tickets have the new status
- THEN the confirmation is not available

#### Scenario: Cancellation

- WHEN the user closes the window without the confirmation
- THEN the application changes nothing in Notion, and the tickets stay selected

### Requirement: Changes in Notion

The application SHALL change only the selected column of the confirmed tickets.
The application SHALL read the status of a ticket in Notion immediately before it changes this ticket.

#### Scenario: Status as in the window

- WHEN the status in Notion is the one that the window showed
- THEN the application writes the new status in Notion
- AND the ticket has the new status in todai

#### Scenario: Status that changed

- WHEN the status in Notion is not the one that the window showed
- THEN the application does not change this ticket, and lists it with its current status

#### Scenario: Status that is not permitted

- WHEN the settings do not have the new status
- THEN the application refuses the change

#### Scenario: Status that Notion does not have

- WHEN a person deleted the new status in Notion
- THEN the application creates no status, and tells the cause

#### Scenario: Finished status

- WHEN the new status is a finished status of the tickets
- THEN the ticket is complete in todai

### Requirement: Progress and results

The application SHALL show the progress of the changes and the result of each ticket.

#### Scenario: Progress

- WHEN the application writes the changes
- THEN the window shows the number of tickets that are done, and a "Stop" button

#### Scenario: Stop

- WHEN the user selects "Stop"
- THEN the application completes the current ticket and does not start the next one
- AND the changes that are done stay in Notion

#### Scenario: Escape during the changes

- WHEN the user presses Escape during the changes
- THEN the window stays open

#### Scenario: All the changes are done

- WHEN each ticket has its new status
- THEN the window gives the number of tickets, and the selection ends

#### Scenario: Some changes are done

- WHEN some tickets do not have the new status after the changes
- THEN only these tickets stay selected

#### Scenario: Failure

- WHEN the application cannot change a ticket
- THEN it continues with the next ticket
- AND the window lists this ticket with the cause and "Try again"

#### Scenario: Retry

- WHEN the user selects "Try again"
- THEN the application changes only the tickets that failed

#### Scenario: Token without permission

- WHEN Notion refuses the changes because of the permissions of the token
- THEN the window tells that the token cannot update pages
- AND the application stops after two consecutive refusals

#### Scenario: Connection lost

- WHEN two consecutive tickets have a connection problem
- THEN the application stops, and lists the other tickets as not done

#### Scenario: Limit of Notion

- WHEN Notion asks the application to wait
- THEN the window shows the time, and the application continues after it

### Requirement: Settings of the bulk edit

The application SHALL let the user select the column and the statuses of the bulk edit in the settings.
The application SHALL keep these settings in the workspace, and not share them with the team.

#### Scenario: First use

- WHEN the user opens the settings of the bulk edit for the first time
- THEN the column is the status column of the tickets, and no status is selected

#### Scenario: Columns

- WHEN the user opens the list of the columns
- THEN it has the Status and Select columns of the database of the tickets

#### Scenario: New column

- WHEN the user selects a different column
- THEN the window shows the statuses of this column, and none is selected

#### Scenario: Selected statuses

- WHEN the user selects statuses and saves
- THEN the bar gives these statuses only, in the order of Notion

#### Scenario: Deleted column or status

- WHEN Notion does not have the column or a status anymore
- THEN the application does not use it, and the settings tell the cause

#### Scenario: No synced tickets

- WHEN the workspace has no database of tickets
- THEN the settings do not show the bulk edit
