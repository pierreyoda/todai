## ADDED Requirements

### Requirement: Merge of sprints from Notion

The application SHALL merge the name and the days of a linked sprint without a question.

#### Scenario: Different days

- GIVEN a sprint that has the same page on both sides
- WHEN the two sides have different days
- THEN the application keeps the most recent days

#### Scenario: Own sprint

- WHEN both sides changed the days of an own sprint to different values
- THEN the application asks the user

### Requirement: One sprint for each page

The application SHALL keep only one sprint for each Notion page after a pull.

#### Scenario: Own sprint and new sprint

- GIVEN an own sprint that the application linked to a page
- WHEN the team version contains a different sprint for the same page
- THEN the application keeps the oldest sprint and deletes the other one

#### Scenario: Tickets of the two sprints

- WHEN the deleted sprint has tickets
- THEN the tickets are in the sprint that stays

#### Scenario: Goals

- WHEN the two sprints have different goals
- THEN the sprint that stays has the two goals
