## ADDED Requirements

### Requirement: Sprint database

The application SHALL get the sprints from Notion only after the user confirms the sprint database.

#### Scenario: Suggestion

- GIVEN a chantier database with a relation to a sprint database
- WHEN the user opens the setup window
- THEN the window suggests this database and its date columns

#### Scenario: Relation of the tickets only

- GIVEN a ticket database with a relation to a sprint database
- WHEN the chantiers have no relation to the sprints
- THEN the window suggests the sprint database of the tickets

#### Scenario: One date column

- WHEN the sprint database has only one date column
- THEN the application uses its start and its end

#### Scenario: Result before the confirmation

- WHEN the window shows the setup
- THEN it lists the sprints that arrive and the sprints of todai that become one of them

#### Scenario: No chantier database

- WHEN the workspace has no chantier database
- THEN the window tells the user to set it first

#### Scenario: No related database

- WHEN no related database has a date column
- THEN the window shows the cause and changes nothing

### Requirement: Sprints that arrive

The application SHALL create the current sprint and the next three sprints of Notion without a question.

#### Scenario: Setup

- GIVEN a sprint database with one current sprint and ten next sprints
- WHEN the user confirms the setup
- THEN the application has the current sprint and the first three next sprints

#### Scenario: New sprint

- WHEN a sprint of todai starts
- THEN the next check creates the third sprint after it

#### Scenario: Old sprints

- WHEN a sprint ended before the setup
- THEN the application does not create it

#### Scenario: Page without days

- WHEN a page has no start day or no end day
- THEN the application does not create a sprint for it

### Requirement: Values of a sprint from Notion

The application SHALL show the name and the days from Notion as read-only.

#### Scenario: New days in Notion

- WHEN a person changes the days of a sprint in Notion
- THEN the next check changes its days in todai

#### Scenario: Goal

- WHEN a check changes a linked sprint
- THEN its goal and its tickets do not change

#### Scenario: Edit window

- WHEN the user edits a linked sprint
- THEN the user can change only its goal

#### Scenario: Incorrect days in Notion

- WHEN the end day of a page is before its start day
- THEN its sprint keeps its last days

### Requirement: Existing sprints

The application SHALL link an own sprint to the Notion sprint that has the same days.

#### Scenario: Same days

- GIVEN an own sprint with tickets and a goal
- WHEN a Notion sprint has the same days
- THEN the own sprint gets its name and keeps its tickets and its goal

#### Scenario: Different days

- WHEN no Notion sprint has the days of an own sprint
- THEN the own sprint does not change

### Requirement: Checks of the sprints

The application SHALL refresh the sprints from Notion without an action of the user.

#### Scenario: Open the sprints

- GIVEN a last check that is more than 5 minutes old
- WHEN the user opens the page of the sprints
- THEN the application reads the sprint database

#### Scenario: Different page

- GIVEN a last check that is more than one day old
- WHEN the application shows a different page
- THEN the application reads the sprint database

#### Scenario: Notion is not available

- WHEN the application cannot read Notion
- THEN the sprints keep their last values and the page shows the cause

#### Scenario: Missing column

- WHEN a selected column does not exist in Notion anymore
- THEN the sprints do not change and the application asks the user to select the columns

### Requirement: Page of a sprint that is gone

The application SHALL NOT delete a sprint that a person used because its page is gone.

#### Scenario: Unused sprint

- GIVEN a sprint from Notion without a ticket and without a goal
- WHEN its page goes to the trash
- THEN the next check deletes the sprint

#### Scenario: Used sprint

- GIVEN a sprint from Notion with tickets
- WHEN its page goes to the trash
- THEN the sprint stays and its page offers to keep it or to delete it

#### Scenario: Page that returns

- WHEN the page of a sprint returns
- THEN the sprint returns or the message goes away

#### Scenario: Incomplete check

- WHEN a check stops before the end
- THEN the application creates and deletes no sprint

### Requirement: Offer to move tickets to their Notion sprint

The application SHALL offer to move the tickets that are in a different sprint in Notion.
The application SHALL NOT move a ticket before the user accepts.

#### Scenario: Different sprint

- GIVEN an incomplete ticket that is not in Sprint 43 in todai
- WHEN its page is in Sprint 43 in Notion
- THEN the page of the sprints offers to move it to Sprint 43

#### Scenario: More than one sprint

- WHEN the page of a ticket is in the current sprint and in other sprints
- THEN the application offers the current sprint

#### Scenario: Sprint that Notion also has

- GIVEN a ticket in the next sprint in todai
- WHEN its page is in the current sprint and in the next sprint in Notion
- THEN the application does not offer to move it

#### Scenario: Sprints that ended

- WHEN all the sprints of the page ended
- THEN the application does not offer to move the ticket

#### Scenario: Ticket of a different person

- WHEN a synced ticket is not assigned to the user
- THEN the application does not offer to move it

#### Scenario: Accept

- WHEN the user selects "Move them"
- THEN the tickets go to the sprint and keep their day, their chantier, and their order

#### Scenario: Refuse

- WHEN the user leaves a ticket out
- THEN the application does not offer it again for this sprint

### Requirement: Stop of the use of the sprint database

The application SHALL keep the sprints that a person used when the user stops the use of the sprint database.

#### Scenario: Stop

- WHEN the user stops the use of the sprint database
- THEN the used sprints become own sprints and the application deletes the unused ones

#### Scenario: Different chantier database

- WHEN the user selects a different chantier database
- THEN the application stops the use of the sprint database in the same way

### Requirement: No change of the sprints in Notion

The application SHALL NOT change the sprints or the tickets in Notion.

#### Scenario: Move in todai

- WHEN the user moves a ticket to a different sprint in todai
- THEN the application sends no change to Notion
