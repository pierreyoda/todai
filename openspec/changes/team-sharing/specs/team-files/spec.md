## ADDED Requirements

### Requirement: Folder structure

The application SHALL store the data of a team in the structure that `design.md` defines.

#### Scenario: Path of a ticket

- WHEN the application publishes a ticket with a `createdAt` value in 2026-12 in UTC
- THEN its path is `tickets/2026-12/<id>.json`

#### Scenario: Stable path

- WHEN the user changes the day of a ticket
- THEN the path of the ticket does not change

### Requirement: Constant content

The application SHALL write the same bytes for the same data.

#### Scenario: No change

- GIVEN a file that the application pulled
- WHEN the application writes the same data again
- THEN the bytes are identical

### Requirement: Format version

The application SHALL refuse a team folder with a newer `formatVersion`.

#### Scenario: Newer version

- WHEN `formatVersion` is newer than the supported version
- THEN the application refuses the pull and the push
- AND the application asks the user to update todai

### Requirement: Deleted items

The application SHALL keep the file of a deleted item and set its `deletedAt` value.

#### Scenario: Old copy

- GIVEN a teammate who has an old copy of a deleted ticket without changes
- WHEN the teammate pushes
- THEN the ticket stays deleted

### Requirement: Incorrect files

The application SHALL ignore an incorrect file and continue the pull.

#### Scenario: Invalid JSON

- WHEN a file is not valid JSON, or a field has an incorrect type
- THEN the application pulls the other files
- AND the application shows the path and the cause
- AND the application does not overwrite the file

#### Scenario: Incorrect ID

- WHEN the ID in a file is different from its file name
- THEN the application treats the file as incorrect

#### Scenario: Unknown reference

- WHEN a ticket refers to a sprint that the application does not have
- THEN the application shows the ticket without a sprint
- AND the application keeps the reference in the file

### Requirement: Private data

The application SHALL NOT publish tokens, storage settings, link statuses, notes that are not shared, or dismissed chantiers.

#### Scenario: Push with private notes

- GIVEN a workspace with one shared note and one private note
- WHEN the user pushes
- THEN the team folder contains only the shared note
