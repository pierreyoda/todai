## MODIFIED Requirements

### Requirement: Backlog

The application SHALL show the incomplete tickets that have no day and no sprint in a backlog.
The backlog SHALL contain a synced ticket only if it is assigned to the user.

#### Scenario: Plan a ticket from the backlog

- GIVEN a ticket in the backlog
- WHEN the user sets its day or its sprint
- THEN the ticket leaves the backlog

#### Scenario: Synced ticket of the user

- GIVEN a synced ticket without a day and a sprint
- WHEN the people of its page in Notion contain the user
- THEN the backlog shows the ticket

#### Scenario: Synced ticket of a different person

- WHEN a synced ticket is not assigned to the user in Notion or in todai
- THEN the backlog does not show it and the page of its chantier shows it

#### Scenario: Assignee in todai

- WHEN the user is the assignee in todai of a synced ticket without a day and a sprint
- THEN the backlog shows the ticket
