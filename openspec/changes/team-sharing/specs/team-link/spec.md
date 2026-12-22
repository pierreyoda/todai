## ADDED Requirements

### Requirement: Link a workspace

The application SHALL link a workspace to at most one team folder. A workspace without a link is local.

#### Scenario: Create a team folder

- GIVEN a local workspace
- WHEN the user links it to an empty team folder
- THEN the application proposes `team.json` and the member file of the user
- AND the application does not publish the tickets before the first push

#### Scenario: Team folder that waits for a merge

- GIVEN a new team folder with an open pull request
- WHEN a teammate tries to join the team
- THEN the application tells the teammate that the folder contains no team yet

#### Scenario: Join a team

- WHEN the user joins a team folder that contains `team.json`
- THEN the application creates a new workspace
- AND the application pulls the team folder into it
- AND the first push of the user adds their member file

#### Scenario: Link to a team folder in use

- GIVEN a local workspace that contains tickets
- WHEN the user links it to a folder that contains `team.json`
- THEN the application refuses the link and offers to join the team

### Requirement: Confirm the shared scope

The application SHALL tell the user what the team can read before it creates a link.

#### Scenario: Workspace with tickets

- WHEN the user links a workspace that contains tickets
- THEN the application shows the number of tickets that a push shares
- AND the application creates the link only after a confirmation

### Requirement: GitHub identity

The application SHALL use the GitHub username of the workspace as the identity of the user.

#### Scenario: No GitHub account

- WHEN the workspace has no connected GitHub account
- THEN the application refuses the link and asks for a connection

#### Scenario: Different account

- GIVEN a linked workspace
- WHEN the user connects a different GitHub account
- THEN the application stops the pull and the push until the user confirms the new identity

### Requirement: Check of the storage

The application SHALL check the access to the storage before it creates a link.

#### Scenario: Storage not accessible

- WHEN the application cannot read the storage
- THEN the application does not create the link
- AND the application shows the cause

### Requirement: Change of location

The application SHALL let the user move the link of a workspace to a different location of the same team.

#### Scenario: Same team

- GIVEN a copy of the team folder in a different repository
- WHEN the user selects this repository and `team.json` has the same ID
- THEN the application changes the link and keeps the local changes

#### Scenario: Different team

- WHEN `team.json` has a different ID
- THEN the application refuses the change

### Requirement: Remove a link

The application SHALL let the user remove the link of a workspace.

#### Scenario: Remove

- WHEN the user removes the link
- THEN the local tickets and notes stay
- AND the files in the storage do not change
- AND an open pull request stays open, and the application shows its link
