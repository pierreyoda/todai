## ADDED Requirements

### Requirement: Cancelled tickets

The application SHALL show the cancelled tickets apart in the progress of the chantiers, the sprints, and Team View.
The application SHALL NOT include the cancelled tickets in the percentage and in the number of tickets.

#### Scenario: Status that is cancelled

- GIVEN "Annulation" is a cancelled status
- WHEN a synced ticket has this status
- THEN the bar shows it after its end, as dots that fade
- AND the text gives the number of cancelled tickets

#### Scenario: Finished status

- GIVEN a cancelled status is in the finished group of Notion
- WHEN a ticket has this status
- THEN the ticket is cancelled, and it is not in the completed part

#### Scenario: Donut

- WHEN the user opens a chantier that has cancelled tickets
- THEN the donut shows them as a dotted slice, and the legend has the item "cancelled"
- AND the user can highlight this slice, as the other slices

#### Scenario: No cancelled ticket

- WHEN a chantier or a sprint has no cancelled ticket
- THEN the bar, the donut, and the text do not mention them

#### Scenario: All the tickets are cancelled

- WHEN all the tickets of a sprint or a chantier are cancelled
- THEN the view shows only the dots, and no percentage

#### Scenario: Constellation

- GIVEN a person has a cancelled ticket in a chantier
- WHEN the user opens the Constellation
- THEN a hollow light goes from the chantier to the person, and it goes out
- AND the ring of the chantier shows the dots

#### Scenario: Person with only cancelled tickets

- WHEN all the tickets of a person in a chantier are cancelled
- THEN the line between them is dotted

#### Scenario: Less motion

- WHEN the user prefers less motion
- THEN the lights do not move

### Requirement: Selection of the cancelled statuses

The application SHALL let the user select the cancelled statuses in the window "Statuses of the tickets".
The application SHALL keep this selection in the workspace, and not share it with the team.

#### Scenario: First selection

- WHEN the user did not change the selection
- THEN the status "Annulation" is cancelled, if Notion has it

#### Scenario: Settings of the integrations

- GIVEN Notion gave the statuses of the tickets
- WHEN the user opens the settings of the integrations
- THEN the section "Synced tickets" shows the cancelled statuses
- AND a button opens the window "Statuses of the tickets"

#### Scenario: One meaning for each status

- WHEN the user selects "Cancelled" for an almost done status
- THEN this status is cancelled, and it is not almost done

#### Scenario: Finished status in the window

- WHEN a status completes the tickets
- THEN the user can select "Completed" or "Cancelled" for it

#### Scenario: Change of the selection

- WHEN the user saves a different selection
- THEN all the bars, the donuts, and the Constellation change immediately
