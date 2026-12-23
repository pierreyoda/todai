## ADDED Requirements

### Requirement: Merge of the teams of a sprint

The application SHALL merge the teams of a sprint without a question.

#### Scenario: Two selections

- WHEN both sides changed the teams of a sprint
- THEN the application keeps the most recent selection

#### Scenario: First selection

- GIVEN a sprint without teams in the team folder
- WHEN the user selects teams, and a teammate changes the goal of the sprint
- THEN a pull keeps the teams and the new goal

#### Scenario: Two members

- WHEN two members add their Notion ID on the two sides
- THEN the sprint has the two IDs after a pull

#### Scenario: Duplicate sprints

- WHEN a pull finds two sprints with the same page, and only one is synced
- THEN the sprint that stays has the teams of the synced one
