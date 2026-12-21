## ADDED Requirements

### Requirement: Optional day

The application SHALL let a ticket have one day or no day.

#### Scenario: Create a ticket without a day

- WHEN the user creates a ticket in the backlog
- THEN the ticket has no day
- AND the ticket does not appear in the calendar

#### Scenario: Remove the day

- WHEN the user removes the day of a ticket
- THEN the ticket keeps its sprint, its chantier, and its assignee

#### Scenario: Unfinished tickets

- WHEN a ticket without a day is incomplete
- THEN the banner for unfinished tickets does not show it

### Requirement: Backlog

The application SHALL show the incomplete tickets that have no day and no sprint in a backlog.

#### Scenario: Plan a ticket from the backlog

- GIVEN a ticket in the backlog
- WHEN the user sets its day or its sprint
- THEN the ticket leaves the backlog

### Requirement: Sprints

The application SHALL let the user create, change, and delete sprints. A sprint has a name, a start day, and an end day.

#### Scenario: Incorrect dates

- WHEN the end day is before the start day
- THEN the application refuses the sprint and shows the cause

#### Scenario: Assign a ticket to a sprint

- GIVEN a ticket in a sprint
- WHEN the user assigns the ticket to a different sprint
- THEN the ticket is only in the new sprint

#### Scenario: Day outside the sprint

- WHEN the day of a ticket is outside the dates of its sprint
- THEN the application keeps the two values

#### Scenario: Delete a sprint

- WHEN the user deletes a sprint
- THEN its tickets stay, without a sprint

### Requirement: End of a sprint

The application SHALL offer to move the incomplete tickets of a sprint after its end day.

#### Scenario: Next sprint available

- GIVEN a sprint that ended with incomplete tickets
- WHEN a later sprint exists
- THEN the application offers to move the tickets to the next sprint
- AND the tickets stay in place until the user accepts

#### Scenario: No next sprint

- GIVEN a sprint that ended with incomplete tickets
- WHEN no later sprint exists
- THEN the application offers to move the tickets to the backlog

### Requirement: Chantiers

The application SHALL let the user create, change, complete, and delete chantiers. A ticket has one chantier or no chantier.

#### Scenario: Independent of the sprint

- WHEN the user changes the sprint of a ticket
- THEN the chantier of the ticket does not change

#### Scenario: Progress

- WHEN the user opens a chantier
- THEN the application shows its tickets and the number of completed tickets

#### Scenario: Delete a chantier

- WHEN the user deletes a chantier
- THEN its tickets stay, without a chantier

### Requirement: Assignee

The application SHALL let a ticket have one assignee or no assignee.

#### Scenario: Select an assignee

- GIVEN a workspace that is linked to a team
- WHEN the user opens the assignee list
- THEN the list shows the members of the team

#### Scenario: Local workspace

- WHEN a workspace is local
- THEN the application does not show the assignee field

### Requirement: One order

The application SHALL keep one order for all the tickets of a workspace.

#### Scenario: Reorder in one view

- WHEN the user moves ticket A before ticket B in a sprint
- THEN ticket A is before ticket B in all the views that show them

#### Scenario: Change of day

- WHEN the user moves a ticket to a different day
- THEN the ticket keeps its place in the order

#### Scenario: Move between equal positions

- GIVEN tickets that have the same position after a pull
- WHEN the user moves a ticket between them
- THEN the application gives them different positions and keeps their order

#### Scenario: Equal positions

- WHEN two tickets have the same position
- THEN the application sorts them by ID

### Requirement: Search without a day

The application SHALL find tickets that have no day.

#### Scenario: Open a result

- WHEN the user selects a result that has no day
- THEN the application opens the ticket
