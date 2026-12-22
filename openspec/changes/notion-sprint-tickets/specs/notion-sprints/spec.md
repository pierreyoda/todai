## MODIFIED Requirements

### Requirement: Offer to move tickets to their Notion sprint

The application SHALL offer to move the tickets that are in a different sprint in Notion.
The application SHALL make this offer only for a sprint that is not synced.
The application SHALL NOT move a ticket to a sprint that is not synced before the user accepts.

#### Scenario: Different sprint

- GIVEN an incomplete ticket that is not in Sprint 43 in todai, and Sprint 43 is not synced
- WHEN its page is in Sprint 43 in Notion
- THEN the page of the sprints offers to move it to Sprint 43

#### Scenario: Synced sprint

- WHEN the page of a synced ticket is in a synced sprint
- THEN the application moves the ticket at a check and makes no offer

#### Scenario: Regular ticket and synced sprint

- WHEN the page of a regular ticket is in a synced sprint
- THEN the application makes no offer for this ticket

#### Scenario: Ticket in a synced sprint

- GIVEN a ticket that Notion put in a synced sprint
- WHEN this sprint did not end
- THEN the application does not offer to move the ticket

#### Scenario: More than one sprint

- WHEN the page of a ticket is in the current sprint and in other sprints
- THEN the application offers the current sprint

#### Scenario: Sprint that Notion also has

- GIVEN a ticket in the next sprint in todai
- WHEN its page is in the current sprint and in the next sprint in Notion
- THEN the application does not offer to move it

#### Scenario: Sprints that ended

- WHEN all the sprints of the page ended
- THEN the application does not offer to move the ticket

#### Scenario: Ticket of a different person

- WHEN a synced ticket is not assigned to the user
- THEN the application does not offer to move it

#### Scenario: Accept

- WHEN the user selects "Move them"
- THEN the tickets go to the sprint and keep their day, their chantier, and their order

#### Scenario: Refuse

- WHEN the user leaves a ticket out
- THEN the application does not offer it again for this sprint
