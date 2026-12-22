## ADDED Requirements

### Requirement: Merge of the sprint and of the chantier of a synced ticket

The application SHALL merge the sprint and the chantier of a synced ticket without a question.

#### Scenario: Different sprints

- GIVEN a ticket that is synced with the same page on both sides
- WHEN the two sides changed its sprint to different values
- THEN the application keeps the most recent sprint

#### Scenario: Different chantiers

- GIVEN a ticket that is synced with the same page on both sides
- WHEN the two sides changed its chantier to different values
- THEN the application keeps the most recent chantier

#### Scenario: Regular ticket

- WHEN both sides changed the sprint of a regular ticket to different values
- THEN the application asks the user

### Requirement: Merge of synced sprints and added chantiers

The application SHALL merge the switch of a sprint and the mark of an added chantier without a question.

#### Scenario: Switch

- WHEN both sides changed the switch of a sprint
- THEN the application keeps the most recent change

#### Scenario: Chantier that a member moved

- GIVEN a chantier that a sprint added
- WHEN one member moves it to the chantiers of the user and a different member changes its color
- THEN the chantier is with the chantiers of the user after a pull

#### Scenario: Duplicate chantiers

- WHEN a pull finds an added chantier and a chantier of the user with the same page
- THEN the chantier that stays is with the chantiers of the user

#### Scenario: Duplicate sprints

- WHEN a pull finds two sprints with the same page, and only one is synced
- THEN the sprint that stays is synced
