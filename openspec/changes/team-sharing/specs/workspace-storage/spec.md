## ADDED Requirements

### Requirement: New schema

The application SHALL create workspace databases with the new schema and a new `application_id`.

#### Scenario: New workspace

- WHEN the user creates a workspace
- THEN its database supports days, sprints, chantiers, assignees, and synchronization

### Requirement: Previous workspaces

The application SHALL refuse a workspace database with the previous schema. It SHALL NOT change the file.

#### Scenario: Open a previous workspace

- WHEN the user opens a workspace with the previous schema
- THEN the application tells the user that its data is not transferred yet
- AND the bytes of the file do not change

#### Scenario: Restore a previous backup

- WHEN the user restores a backup with the previous schema
- THEN the application refuses it
- AND the backup file does not change

#### Scenario: Active workspace

- GIVEN an active workspace with the previous schema
- WHEN the application starts
- THEN the user can create or select a different workspace
