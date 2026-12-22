## MODIFIED Requirements

### Requirement: End of a sprint

The application SHALL offer to move the incomplete tickets of a sprint after its end day.
For a synced sprint, the application SHALL offer only the regular tickets and the synced tickets of the user.

#### Scenario: Next sprint available

- GIVEN a sprint that ended with incomplete tickets
- WHEN a later sprint exists
- THEN the application offers to move the tickets to the next sprint
- AND the tickets stay in place until the user accepts

#### Scenario: No next sprint

- GIVEN a sprint that ended with incomplete tickets
- WHEN no later sprint exists
- THEN the application offers to move the tickets to the backlog

#### Scenario: Tickets that Notion already moved

- GIVEN a sprint that ended with incomplete tickets, and a next sprint that is not synced
- WHEN some of them are in the next sprint in Notion
- THEN the same message offers to move all the tickets or only these

#### Scenario: Next sprint that is synced

- GIVEN a synced sprint that ended, and a next sprint that is synced
- WHEN Notion has an incomplete ticket in the next sprint
- THEN the message does not count this ticket and the next check moves it

#### Scenario: Tickets of other people

- GIVEN a synced sprint that ended
- WHEN its incomplete synced tickets are assigned to other people
- THEN the message does not count these tickets
