## ADDED Requirements

### Requirement: Teams in the file of a sprint

The application SHALL store the selected teams in the file of a sprint.

#### Scenario: Teammate

- WHEN a teammate pulls a sprint with selected teams
- THEN their checks keep the tickets of the same teams

#### Scenario: Sprint without a selection

- WHEN a sprint has no selection of teams
- THEN its file does not have the fields `teams` and `teamPeople`

#### Scenario: Own sprint

- WHEN a sprint does not come from Notion
- THEN its file has no teams
