## ADDED Requirements

### Requirement: Record of the scope

The application SHALL record when a ticket enters or leaves a sprint or a chantier.

#### Scenario: New ticket in the sprint

- GIVEN a current sprint of 186 points
- WHEN the user adds a ticket of 8 points on 14 December
- THEN the scope in the charts is 186 before this day, and 194 after it

#### Scenario: Ticket that goes to the next sprint

- WHEN a ticket goes from a sprint to the next one
- THEN the scope of the first sprint goes down on this day, and not on the days before
- AND the scope of the next sprint goes up on this day

#### Scenario: Deleted ticket

- WHEN the user deletes a ticket
- THEN it leaves the scope on this day
- AND it enters again on the day when the user restores it

#### Scenario: Change from Notion or from the team

- WHEN a synchronization changes the sprint of a ticket
- THEN todai records it as a change by the user

#### Scenario: Change of a weight

- WHEN the weight of a ticket changes
- THEN the scope and the completed points use the new weight for all the days

#### Scenario: Cancelled ticket

- WHEN a ticket is cancelled
- THEN the scope does not contain it, also for the days before

#### Scenario: Two teammates

- WHEN the user pushes to the team
- THEN the files of the team do not contain the record

### Requirement: Scope before the record

The application SHALL tell which part of the scope is an estimate.

#### Scenario: Sprint that started before the record

- GIVEN a sprint started before the update of todai
- WHEN the user opens its charts
- THEN dots show the scope before the start of the record
- AND the details tell that this part is an estimate

#### Scenario: First read from Notion

- GIVEN a sprint in todai without its tickets
- WHEN the user synchronizes its tickets for the first time
- THEN the charts do not show these tickets as added on this day

#### Scenario: Sprint after the start of the record

- GIVEN todai recorded a sprint from its first day
- WHEN the user opens its charts
- THEN no part of its scope is an estimate
