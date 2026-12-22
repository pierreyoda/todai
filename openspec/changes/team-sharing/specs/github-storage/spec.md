## ADDED Requirements

### Requirement: Private GitHub repository

The application SHALL store a team folder in a private repository on github.com. It SHALL NOT support other git hosts.

#### Scenario: Select a repository

- WHEN the user links a workspace
- THEN the application asks for a repository, a branch, and a folder
- AND the application proposes the default branch

#### Scenario: Public repository

- WHEN the selected repository is public
- THEN the application refuses the link and shows the cause

#### Scenario: Repository that becomes public

- GIVEN a linked workspace
- WHEN the repository is public at the start of a push
- THEN the application stops the push and tells the user

#### Scenario: Empty repository

- WHEN the repository has no commit
- THEN the application refuses the link
- AND the application tells the user to add a first file on GitHub

#### Scenario: Read-only access

- GIVEN a user who can only read the repository
- WHEN the user pushes
- THEN the application stops the push and tells the user that write access is necessary

#### Scenario: Other files in the repository

- WHEN the repository contains files outside the team folder
- THEN the application does not change them

### Requirement: Push through a pull request

The application SHALL publish each change through a pull request. It SHALL NOT commit directly to the team branch.

#### Scenario: First push

- GIVEN no open pull request for the workspace
- WHEN the user pushes three changed tickets
- THEN the application makes one commit that contains the three files
- AND the application opens a pull request to the team branch

#### Scenario: Push during a review

- GIVEN an open pull request for the workspace
- WHEN the user pushes other changes
- THEN the application updates the same pull request
- AND the review comments stay

#### Scenario: Interrupted push

- GIVEN a push that stopped before the application opened the pull request
- WHEN the user pushes again
- THEN the application uses the same branch and opens one pull request

#### Scenario: Two computers

- GIVEN a user who linked the same team on two computers
- WHEN the user pushes from the two computers
- THEN each computer has its own pull request

### Requirement: Merge choice

The application SHALL let the user select "Merge now" or "Request a review" at each push.

#### Scenario: Merge now

- WHEN the user selects "Merge now" and the repository permits the merge
- THEN the application merges the pull request and deletes its branch
- AND the changes are in the team version

#### Scenario: Request a review

- WHEN the user selects "Request a review"
- THEN the pull request stays open
- AND the user can select reviewers from the members of the team

#### Scenario: Repository rules

- GIVEN a repository that requires a review or a check
- WHEN the user selects "Merge now"
- THEN the pull request stays open
- AND the application shows why GitHub refused the merge

#### Scenario: Merge changes that are in review

- GIVEN an open pull request with changes in review
- WHEN the user selects "Merge now" for new changes
- THEN the application tells the user that the merge includes the changes in review
- AND the application merges only after a confirmation

#### Scenario: Merge without new changes

- GIVEN an open pull request and no new local change
- WHEN the user opens the push window
- THEN the user can merge the pull request

#### Scenario: Teammate merges first

- GIVEN a teammate who changed the same ticket
- WHEN the pull request of the teammate is merged first
- THEN GitHub refuses the merge of the user
- AND the application pulls, merges by field, and updates the pull request

### Requirement: Changes in review

The application SHALL show which local changes wait in a pull request.

#### Scenario: Status

- GIVEN an open pull request
- WHEN the user opens the workspace
- THEN the application shows the number of items in review
- AND the application shows a link to the pull request

#### Scenario: Teammates

- WHEN a teammate pulls before the merge
- THEN the teammate does not get the changes in review

#### Scenario: Change after a proposal

- GIVEN a title that the user proposed and then changed again
- WHEN the pull request is merged and the user pulls
- THEN the most recent local title stays, without a conflict

#### Scenario: Out-of-date pull request

- GIVEN an open pull request that conflicts with the team version
- WHEN the user pulls
- THEN the application tells the user to push again to update the pull request

### Requirement: Closed pull requests

The application SHALL keep the local changes when a pull request is closed without a merge.

#### Scenario: Push again

- GIVEN a pull request that was closed without a merge
- WHEN the user pushes again
- THEN the application opens a new pull request

#### Scenario: Discard the changes

- GIVEN a pull request that was closed without a merge
- WHEN the user discards the changes and confirms
- THEN the application makes a backup of the workspace
- AND the tickets of the pull request get the content of the team version
- AND the tickets that are not in the team version are deleted

### Requirement: Commits of other people

The application SHALL keep the commits that other people add to its branch.

#### Scenario: Reviewer changes a ticket

- GIVEN a reviewer who committed a change to the branch of the pull request
- WHEN the user pushes again
- THEN the application merges the change of the reviewer by field
- AND the application does not use a forced push

### Requirement: Text of the pull request

The application SHALL describe the changes of a pull request in words.

#### Scenario: Description

- WHEN the application opens or updates a pull request
- THEN the description lists the changed items and their changed fields
- AND the description does not contain the text of descriptions or notes

#### Scenario: Special text in a title

- WHEN the title of a ticket contains `@octocat` or `fixes #12`
- THEN the pull request sends no notification to this user
- AND the merge does not close the issue, also when a person merges on GitHub
