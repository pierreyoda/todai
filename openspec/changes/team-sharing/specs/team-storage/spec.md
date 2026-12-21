## ADDED Requirements

### Requirement: Same behavior for all storages

The application SHALL use the same files and the same merge rules for all storages.

#### Scenario: Contract tests

- WHEN a new storage is added
- THEN it passes the same contract tests as the other storages

#### Scenario: Storage without proposals

- GIVEN a storage that has no proposals
- WHEN the user pushes
- THEN the changes are in the team version immediately
- AND the application does not ask how to merge

### Requirement: Conditional changes

Each storage SHALL refuse a change if the team version does not have the revision that the application knows.

#### Scenario: Two teammates change the same file

- GIVEN two teammates with the same revision of a file
- WHEN the two teammates publish a change to this file
- THEN the storage accepts only one change
- AND the other teammate gets a refusal

### Requirement: Existing sign-in

Each storage SHALL use the sign-in that the user already has. The application SHALL NOT store passwords or keys of a storage.

#### Scenario: Expired sign-in

- WHEN the sign-in is missing or expired
- THEN the pull or the push stops without a change to the local data
- AND the application tells the user how to sign in

#### Scenario: Access refused

- WHEN the storage refuses the access
- THEN the application shows the location and the refused operation

#### Scenario: Logs

- WHEN the application writes a log or shows an error
- THEN the text contains no token
