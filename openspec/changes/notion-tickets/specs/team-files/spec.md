## ADDED Requirements

### Requirement: Ticket database of the team

The application SHALL store the setup of the ticket database in `notion.json`.

#### Scenario: Setup by a member

- GIVEN a member who started the first synchronization and pushed it
- WHEN a teammate pulls
- THEN the teammate has the same ticket database, columns, and finished statuses

### Requirement: Synced chantiers and tickets

The application SHALL store the switch in the file of a chantier.
The application SHALL store the Notion page in the file of a synced ticket.

#### Scenario: Teammate with a Notion connection

- WHEN a teammate pulls a synced chantier
- THEN the application also synchronizes its tickets for this teammate

#### Scenario: Teammate without a Notion connection

- WHEN a teammate without a Notion connection pulls a synced chantier
- THEN the teammate sees its tickets with their titles, their progress, and their weights

#### Scenario: Regular ticket

- WHEN a ticket is not synced
- THEN its `notionPageId` is `null`

### Requirement: Same ID for the same ticket page

The application SHALL calculate the ID of a new synced ticket and of its link from the Notion page.

#### Scenario: Two members

- WHEN two members start the synchronization of the same chantier before they push
- THEN the team folder has one file for each ticket

### Requirement: Local values of synced tickets

The application SHALL keep the status and the people from Notion local.

#### Scenario: New status with the same progress

- WHEN a check changes only the status or the people of a ticket
- THEN the number of changes to push does not change
