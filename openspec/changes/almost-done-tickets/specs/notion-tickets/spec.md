## ADDED Requirements

### Requirement: Almost done tickets

The application SHALL show the almost done tickets apart in the progress bars of the chantiers and of the sprints.
The application SHALL count each ticket in one part of the bar only.

#### Scenario: Status that is almost done

- GIVEN "STABLE" is an almost done status
- WHEN a synced ticket has this status
- THEN the bar shows it after the completed tickets, in a softer color without stripes
- AND the text gives the number of almost done tickets

#### Scenario: Tickets in progress

- WHEN a ticket is started, and its status is not an almost done status
- THEN the bar shows it with stripes, after the almost done tickets

#### Scenario: Sprint

- WHEN the user opens a sprint or the list of the sprints
- THEN the bar shows the completed tickets, the almost done tickets, and the tickets in progress

#### Scenario: Tickets of the user

- WHEN the page of a sprint shows only the tickets of the user
- THEN the bar "Mine" shows the same three parts for these tickets

#### Scenario: Team Recap

- WHEN Team Recap shows the bar of a chantier for a person, on a card or in the grid
- THEN the bar shows the same three parts for the tickets of this person
- AND the text of a card gives the number of almost done tickets

#### Scenario: Complete ticket

- WHEN the status of a ticket is a finished status
- THEN the ticket is in the completed part, although the user selected this status as almost done

#### Scenario: Board

- WHEN a ticket is almost done
- THEN it stays in the same column of the board, and it is not complete

### Requirement: Selection of the almost done statuses

The application SHALL let the user select the almost done statuses in the window "Statuses of the tickets".
The application SHALL use one selection for all the chantiers and all the sprints of the workspace.
The application SHALL keep this selection in the workspace, and not share it with the team.

#### Scenario: First selection

- WHEN the user did not change the selection
- THEN the statuses "STABLE", "PREPROD", and "PREPROD CHECK" are almost done, if Notion has them

#### Scenario: Settings of the integrations

- GIVEN Notion gave the statuses of the tickets
- WHEN the user opens the settings of the integrations
- THEN the section "Synced tickets" shows the almost done statuses
- AND a button opens the window "Statuses of the tickets"

#### Scenario: Change of the selection

- WHEN the user selects a different status and saves
- THEN the bars of all the chantiers and all the sprints change immediately

#### Scenario: No status

- WHEN the user removes all the statuses from the selection
- THEN no ticket is almost done

#### Scenario: Finished status

- WHEN a status completes the tickets
- THEN the window shows "Completed" for this status, and the user cannot select it

#### Scenario: Return to the order of Notion

- WHEN the user resets the order of the statuses
- THEN the selection of the almost done statuses does not change
