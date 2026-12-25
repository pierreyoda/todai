## ADDED Requirements

### Requirement: Sprint in the floating bar

The application SHALL let the user select a sprint for the selected tickets on the page of a chantier.

#### Scenario: Available sprints

- WHEN tickets are selected on the page of a chantier
- THEN the second row shows the previous sprint and the sprints that did not end, from Notion, then "None"
- AND the sprints are in the order of their dates
- AND it identifies the previous sprint, the current sprint and the next one

#### Scenario: One value or two

- WHEN the user selects a status, a sprint, or the two
- THEN "Review…" is available, and a row without a choice changes nothing

#### Scenario: Choice that is removed

- WHEN the user selects a button that is already selected
- THEN the row has no choice

#### Scenario: Many sprints

- WHEN the sprints do not fit in the bar
- THEN the bar shows them in a menu, with their dates

#### Scenario: Page of a sprint

- WHEN tickets are selected on the page of a sprint
- THEN the bar has no row for the sprint

#### Scenario: No sprint from Notion

- WHEN the workspace has no sprint from Notion
- THEN the bar has no row for the sprint

#### Scenario: Two columns for the sprints

- WHEN two columns of the ticket database relate the tickets to the sprints
- THEN the bar has no row for the sprint

### Requirement: Confirmation of the sprints

The application SHALL show the old sprints and the new sprints of each ticket before it changes them in Notion.

#### Scenario: Changes of the sprints

- WHEN the user selects a sprint and "Review…"
- THEN the window shows each ticket to change, with its old sprints and its new sprints

#### Scenario: Ended sprints

- WHEN a ticket to change has sprints that ended
- THEN the window tells that the ended sprints stay on the tickets

#### Scenario: Only one value changes

- WHEN a ticket already has one of the two selected values
- THEN its line shows only the value that changes

#### Scenario: Ticket with all the values

- WHEN a ticket already has all the selected values
- THEN the window lists it apart, and the application does not change it

#### Scenario: Ticket that can leave todai

- GIVEN only the current sprint of a ticket keeps it in todai
- WHEN the new sprint is not synced, does not include the team of the ticket, or is "None"
- THEN the window gives the number of these tickets, with the cause

### Requirement: Change of the sprints in Notion

The application SHALL replace the sprints of a ticket that did not end with the selected sprint.
The application SHALL keep the ended sprints and the sprints that it does not have.

#### Scenario: Ticket in an ended sprint and in the current sprint

- GIVEN a ticket is in Sprint 41, which ended, and in Sprint 42
- WHEN the user confirms Sprint 43
- THEN the ticket is in Sprint 41 and in Sprint 43 in Notion

#### Scenario: Previous sprint

- GIVEN a ticket is in Sprint 42, which did not end, and Sprint 41 is the last sprint that ended
- WHEN the user confirms Sprint 41
- THEN the ticket is in Sprint 41 in Notion and in todai, and not in Sprint 42

#### Scenario: No sprint

- WHEN the user confirms "None"
- THEN the application removes only the sprints that did not end

#### Scenario: Sprint that is not in todai

- WHEN a ticket has a sprint in Notion that todai does not have
- THEN this sprint stays on the ticket

#### Scenario: Column for one sprint

- WHEN the column of the sprints accepts one page only
- THEN the application writes only the selected sprint, and the window tells it before the confirmation

#### Scenario: More than 25 sprints

- WHEN a ticket has more than 25 sprints in Notion
- THEN the application does not change this ticket, and tells the cause

#### Scenario: Sprint in todai

- WHEN Notion accepts the change
- THEN the ticket is in the selected sprint in todai, or in none
- AND the next refresh does not move it, if Notion did not change

#### Scenario: Sprints that changed

- WHEN the current and next sprints in Notion are not the ones that the window showed
- THEN the application does not change this ticket, and lists it with its current sprints

#### Scenario: Sprint that ended or that Notion does not have

- WHEN the selected sprint ended before the previous one, or a person deleted it, before the change
- THEN the application does not change the ticket, and tells the cause

## MODIFIED Requirements

### Requirement: Floating bar

The application SHALL show a floating bar at the bottom of the list while tickets are selected.

#### Scenario: Content

- WHEN tickets are selected
- THEN the bar shows their number, the name of the column, the available statuses, "Review…", and "Clear"
- AND the bar on the page of a chantier has a second row for the sprint

#### Scenario: Last ticket

- WHEN the user scrolls to the end of the list
- THEN the bar does not hide the last ticket

#### Scenario: Many statuses

- WHEN the statuses do not fit in the bar
- THEN the bar shows them in a menu, and the row of the sprint does not change

#### Scenario: No status in the settings

- WHEN the user did not select statuses in the settings
- THEN the bar shows a button that opens the settings of the bulk edit
- AND the row of the sprint stays available

#### Scenario: Too many tickets

- WHEN more than 100 tickets are selected
- THEN "Review…" is not available and the bar tells the limit

### Requirement: Changes in Notion

The application SHALL change only the selected column and the sprints of the confirmed tickets.
The application SHALL read a ticket in Notion immediately before it changes this ticket.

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

#### Scenario: Status and sprint together

- WHEN the user selects a status and a sprint
- THEN the application writes the two values of a ticket in one request

#### Scenario: One of the two values changed

- WHEN one value in Notion is not the new one, and not the one that the window showed
- THEN the application changes no value of this ticket, and lists it with the current value

#### Scenario: One of the two values is already there

- WHEN a ticket already has one of the two new values in Notion
- THEN the application writes only the other value
