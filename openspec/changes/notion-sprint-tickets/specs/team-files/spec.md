## ADDED Requirements

### Requirement: Synced sprints

The application SHALL store the switch in the file of a sprint.

#### Scenario: Teammate with a Notion connection

- WHEN a teammate pulls a synced sprint
- THEN the application also synchronizes its tickets for this teammate

#### Scenario: Teammate without a Notion connection

- WHEN a teammate without a Notion connection pulls a synced sprint
- THEN the teammate sees its tickets with their titles, their progress, and their chantiers

#### Scenario: Own sprint

- WHEN a sprint does not come from Notion
- THEN its `syncTickets` is `false`

### Requirement: Chantiers that a sprint added

The application SHALL store in the file of a chantier if a sprint added it.

#### Scenario: Teammate

- WHEN a teammate pulls a chantier that a sprint added
- THEN the chantier is in the section "From the sprints" for this teammate

#### Scenario: Two members

- WHEN two members start the synchronization of the same sprint before they push
- THEN the team folder has one file for each ticket and one file for each chantier
