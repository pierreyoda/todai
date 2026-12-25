## MODIFIED Requirements

### Requirement: Page of a sprint with many tickets

The application SHALL let the user see only the tickets of some people in a sprint.
The row of people of `people-in-team` does this.

#### Scenario: Filter

- GIVEN a sprint with tickets of different people
- WHEN the user presses their own avatar
- THEN the page shows the synced tickets of the user and the tickets that are assigned to them

#### Scenario: Sprint without synced tickets

- WHEN a sprint has only regular tickets without an assignee
- THEN the page does not show the row of people

#### Scenario: Order

- WHEN a person is pressed
- THEN the user cannot drag the tickets to change their order, as with the other filters

#### Scenario: Progress

- WHEN a person is pressed
- THEN the page shows the progress of their tickets and the progress of all the tickets

#### Scenario: Choice

- WHEN the user opens a different sprint
- THEN the same people are pressed

#### Scenario: Long list

- WHEN a list or a column of the board has more than 50 tickets
- THEN the page shows 50 tickets and "Show more"
