## ADDED Requirements

### Requirement: Sprint database of the team

The application SHALL store the setup of the sprint database in `notion.json`.

#### Scenario: Setup by a member

- GIVEN a member who confirmed the sprint database and pushed it
- WHEN a teammate pulls
- THEN the teammate has the same database and the same columns

### Requirement: Sprints of the team from Notion

The application SHALL store the Notion page in the file of a linked sprint.

#### Scenario: Teammate without a Notion connection

- WHEN a teammate without a Notion connection pulls
- THEN the teammate sees the sprints with their names and their days

#### Scenario: Own sprint

- WHEN a sprint does not come from Notion
- THEN its `notionPageId` is `null`

### Requirement: Same ID for the same sprint page

The application SHALL calculate the ID of a sprint that it creates from the Notion page.

#### Scenario: Two members

- WHEN two members get the same sprint before they push
- THEN the team folder has one file for this sprint
