## MODIFIED Requirements

### Requirement: No change of the tickets of a sprint in Notion

The application SHALL NOT change data in Notion without a bulk edit that the user confirms.
A bulk edit SHALL change only the selected column and the sprints of the tickets.

#### Scenario: Change in todai

- WHEN the user plans, moves, or deletes a ticket of a synced sprint in todai
- THEN the application sends no change to Notion

#### Scenario: Bulk edit

- WHEN the user confirms a bulk edit
- THEN the application changes the selected column and the sprints of the confirmed tickets, and no other data
