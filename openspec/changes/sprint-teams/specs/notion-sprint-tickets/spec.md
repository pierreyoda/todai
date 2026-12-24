## ADDED Requirements

### Requirement: Selection of the teams

The application SHALL ask for the teams before it starts the synchronization of a sprint.

#### Scenario: List

- WHEN the user turns on "Sync the tickets from Notion" for a sprint
- THEN the window shows each team of the Notion database with its number of tickets in the sprint
- AND it shows a line for the tickets without a team

#### Scenario: Team without a ticket

- WHEN a team has no ticket in the sprint
- THEN the window also shows this team

#### Scenario: Total

- GIVEN a ticket that has two teams
- WHEN the user selects these two teams
- THEN the total counts this ticket one time

#### Scenario: Continue

- WHEN the user selects one or more lines and continues
- THEN the start window shows the numbers for these teams only

#### Scenario: No selection

- WHEN no line is selected
- THEN the user cannot continue

#### Scenario: Cancel

- WHEN the user closes the window
- THEN nothing changes in the workspace

#### Scenario: Chantier

- WHEN the user starts the synchronization of a chantier
- THEN the window does not ask for the teams

### Requirement: First selection of the teams

The application SHALL propose a selection when the window opens.

#### Scenario: Next sprint

- GIVEN a sprint with the selected team "Team A"
- WHEN the user starts the synchronization of the next sprint
- THEN "Team A" is selected in the window

#### Scenario: First sprint

- GIVEN no sprint with selected teams
- WHEN the user is a member of "Team B" in Notion
- THEN "Team B" is selected in the window

#### Scenario: Synced sprint from before

- GIVEN a synced sprint without a selection of teams
- WHEN the user opens the window for this sprint
- THEN all the lines are selected

### Requirement: Tickets of the selected teams

The application SHALL synchronize only the tickets of the selected teams.

#### Scenario: Different team

- WHEN a ticket has only teams that are not selected
- THEN the ticket is not in the sprint in todai

#### Scenario: Two teams

- WHEN a ticket has one selected team and one other team
- THEN the ticket is in the sprint

#### Scenario: Ticket of the user

- GIVEN a ticket of the user
- WHEN its team is not selected
- THEN the ticket is in the sprint

#### Scenario: Ticket of a teammate

- GIVEN a teammate who synchronizes the same sprint
- WHEN their ticket has a team that is not selected
- THEN the ticket stays in the sprint for each member

#### Scenario: Ticket without a team

- WHEN the line "No team" is selected
- THEN the tickets without a team are in the sprint

#### Scenario: New team in Notion

- GIVEN a sprint with all the teams selected
- WHEN Notion gets a new team
- THEN its tickets are also in the sprint

#### Scenario: Ticket that changes team

- WHEN a ticket goes to a team that is not selected
- THEN the next check removes it from the sprint

#### Scenario: Ticket of a synced chantier

- GIVEN a ticket of a synced chantier
- WHEN its team is not selected
- THEN the ticket stays in the chantier, without the sprint

### Requirement: Change of the teams

The application SHALL let the user change the teams of a synced sprint.

#### Scenario: Teams on the page

- WHEN the user opens the page of a synced sprint
- THEN the page shows the names of its teams

#### Scenario: Fewer teams

- WHEN the user removes a team from the selection
- THEN the window tells how many tickets go away and how many stay as regular tickets
- AND nothing changes before the user confirms

#### Scenario: More teams

- WHEN the user adds a team to the selection
- THEN its tickets are in the sprint

#### Scenario: Selection of a teammate

- WHEN a pull changes the teams of a sprint
- THEN the next check reads all the tickets of the sprint

### Requirement: Teams that todai cannot read

The application SHALL keep the tickets of a sprint when Notion does not give the teams.

#### Scenario: Start

- WHEN the ticket database shows no relation to the teams
- THEN the window tells how to give access to the teams in Notion
- AND the user can synchronize all the tickets

#### Scenario: Different column

- GIVEN a ticket database with more than one relation
- WHEN the user selects a different column in the window
- THEN the window shows the pages of this relation as the teams

#### Scenario: Synced sprint

- GIVEN a synced sprint with selected teams
- WHEN Notion does not give the team column anymore
- THEN the page tells it, and the tickets keep their last values
