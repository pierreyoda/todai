## MODIFIED Requirements

### Requirement: Sprints

The application SHALL let the user create, change, and delete sprints. A sprint has a name, a start day, and an end day.
For a sprint from Notion, the application SHALL let the user change only its goal.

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

#### Scenario: Delete a sprint from Notion

- WHEN the page of a sprint is available in Notion
- THEN the application does not let the user delete the sprint

#### Scenario: Empty sprint from Notion that ended

- WHEN a sprint from Notion ended without a ticket and without a goal
- THEN the page of the sprints does not show it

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

#### Scenario: Tickets that Notion already moved

- GIVEN a sprint that ended with incomplete tickets
- WHEN some of them are in the next sprint in Notion
- THEN the same message offers to move all the tickets or only these
