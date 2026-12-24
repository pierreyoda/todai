## MODIFIED Requirements

### Requirement: No change of the sprints in Notion

The application SHALL NOT change the sprints in Notion.
The application SHALL NOT change the tickets in Notion, except the column of a bulk edit that the user confirms.

#### Scenario: Move in todai

- WHEN the user moves a ticket to a different sprint in todai
- THEN the application sends no change to Notion

#### Scenario: Bulk edit

- WHEN the user confirms a bulk edit
- THEN the application changes the selected column of the confirmed tickets, and no other data
