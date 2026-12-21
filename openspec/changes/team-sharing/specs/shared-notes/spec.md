## ADDED Requirements

### Requirement: Private by default

The application SHALL keep a note private until its author shares it.

#### Scenario: New note

- WHEN the user writes a note in a linked workspace
- THEN the note is private
- AND the application shows that it is private

#### Scenario: Share a note

- WHEN the user shares a note
- THEN the next push publishes it in the folder of the user

### Requirement: Stop sharing

The application SHALL let the author stop sharing a note.

#### Scenario: Remove from the team folder

- GIVEN a note that is in the team folder
- WHEN the author stops sharing it
- THEN the next push removes it from the file of the month
- AND after the merge, the next pull of each teammate removes their copy

#### Scenario: Older versions

- WHEN the author stops sharing a note that is in the team folder
- THEN the application tells the author that teammates can have older copies
- AND if the storage keeps previous versions, the application tells the author that the note stays in them

#### Scenario: Other computer of the author

- GIVEN an author who has the shared note on two computers
- WHEN the author stops sharing it on one computer and the other computer pulls
- THEN the note becomes private on the other computer
- AND the application does not delete it

### Requirement: Notes of teammates

The application SHALL show the shared notes of teammates as read-only.

#### Scenario: Notes of a day

- WHEN the user opens a day
- THEN the application shows the note of the user
- AND the application shows the shared notes of teammates with their authors

#### Scenario: Other folders

- WHEN the user pushes
- THEN the application writes notes only in the folder of the user

### Requirement: Two computers

The application SHALL merge the shared notes of the same author by day.

#### Scenario: Different days

- WHEN the author shared notes for different days on two computers
- THEN the two notes stay

#### Scenario: Same day

- WHEN the content is different for the same day
- THEN the application asks the author to select one
