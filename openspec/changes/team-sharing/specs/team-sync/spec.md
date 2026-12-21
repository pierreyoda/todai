## ADDED Requirements

### Requirement: Manual pull

The application SHALL pull only when the user starts it, joins a team, or starts a push.

#### Scenario: Only changed files

- WHEN the user pulls
- THEN the application reads only the files with a new revision

#### Scenario: All or nothing

- WHEN the network fails during a pull
- THEN the local data does not change

#### Scenario: Backup before a change

- WHEN a pull changes local tickets
- THEN the application makes a backup of the workspace first

### Requirement: Manual push

The application SHALL push only when the user starts it.

#### Scenario: Pull first

- WHEN the user pushes
- THEN the application pulls before it publishes

#### Scenario: Nothing to push

- WHEN all local changes are in the team version or in the open proposal
- THEN the application publishes no file

#### Scenario: Interrupted push

- GIVEN a push that stopped before the end
- WHEN the user pushes again
- THEN the application completes the push without duplicate items

### Requirement: No silent overwrite

The application SHALL publish a file only if its revision did not change since the last pull.

#### Scenario: Change by a teammate during a push

- WHEN a teammate changes a file after the pull and before the end of the push
- THEN the storage refuses the change
- AND the application pulls and merges the file again

#### Scenario: New file

- WHEN the application publishes a new file
- THEN the storage refuses the change if the file already exists

### Requirement: Merge by field

The application SHALL merge an item that changed on both sides as `design.md` defines.

#### Scenario: Different fields

- GIVEN a ticket with a new local title
- WHEN the team version has a new assignee for this ticket
- THEN the ticket gets the two changes without a question

#### Scenario: Same value

- WHEN both sides set a field to the same value
- THEN there is no conflict

#### Scenario: Tags

- GIVEN a ticket with tag A
- WHEN one side adds tag B and the other side removes tag A
- THEN the ticket has only tag B

#### Scenario: Position

- WHEN both sides moved the same ticket
- THEN the ticket gets the position from the team version

### Requirement: Conflicts

The application SHALL ask the user to resolve each field that both sides changed to different values.

#### Scenario: Same field

- WHEN both sides changed the title of a ticket
- THEN the application shows the two titles and the author of the change in the team version
- AND the user selects one title

#### Scenario: Deletion and edit

- WHEN one side deleted a ticket and the other side changed it
- THEN the user selects to keep it or to delete it

#### Scenario: Push with a conflict

- WHEN a conflict is not resolved
- THEN the application publishes no file

#### Scenario: Resolve later

- WHEN the user closes the list of conflicts
- THEN the local values stay
- AND the application keeps the conflicts until the user resolves them

### Requirement: Synchronization status

The application SHALL show the status of a linked workspace.

#### Scenario: Local changes

- WHEN local items changed since the last push
- THEN the application shows the number of items to push

#### Scenario: Last pull

- WHEN the user opens a linked workspace
- THEN the application shows the time of the last pull

### Requirement: Local use

The application SHALL let the user work without a network connection.

#### Scenario: Offline

- GIVEN no network connection
- WHEN the user changes a ticket
- THEN the application saves the change in SQLite
- AND the next push shares it
