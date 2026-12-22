## ADDED Requirements

### Requirement: Notion database of the team

The application SHALL store the setup of the Notion database in `notion.json`.

#### Scenario: Setup by a member

- GIVEN a member who selected a database and pushed it
- WHEN a teammate pulls
- THEN the teammate has the same database, columns, and finished statuses

#### Scenario: No database

- WHEN no member selected a database
- THEN the team folder has no `notion.json` file

### Requirement: Notion page of a chantier

The application SHALL store the ID of the Notion page in the file of a linked chantier.

#### Scenario: Unlinked chantier

- WHEN a chantier has no Notion page
- THEN its `notionPageId` is `null`

#### Scenario: Teammate without a Notion connection

- WHEN a teammate without a Notion connection pulls a linked chantier
- THEN the teammate sees its name, its color, its notes, and its completion

### Requirement: Same ID for the same page

The application SHALL calculate the ID of an imported chantier from its Notion page.

#### Scenario: Two imports

- WHEN two members import the same page before they synchronize
- THEN the two chantiers have the same ID and the team folder has one file

### Requirement: Local values from Notion

The application SHALL keep the values from Notion local, with the exception of the name and the completion.

#### Scenario: New status in Notion

- WHEN a refresh changes only the status or the due day of a chantier
- THEN the number of changes to push does not change

#### Scenario: Personal choices

- WHEN the user changes the filters, or refuses a suggestion or a ticket
- THEN the team folder does not change
