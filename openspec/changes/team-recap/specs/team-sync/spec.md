## ADDED Requirements

### Requirement: Merge of the people of Team Recap

The application SHALL merge the selection of the people without a question.

#### Scenario: Different people

- GIVEN two members who each added a different person
- WHEN the second member pulls
- THEN the selection has the two people

#### Scenario: First selection on each side

- GIVEN two members who made a selection before they synchronized
- WHEN the second member pulls
- THEN the selection has all the people of the two sides, and each one only one time

#### Scenario: Removed person

- GIVEN a person that a teammate removed
- WHEN the user pulls after a change of a different person
- THEN the person is not in the selection

#### Scenario: Two orders

- WHEN both sides changed the order
- THEN the application keeps the most recent order
- AND the people that only the other side has go to the end

#### Scenario: Two GitHub usernames

- WHEN both sides associated the same person with different team members
- THEN the application keeps the most recent change

#### Scenario: Same GitHub username for two people

- WHEN two people have the same GitHub username after a merge
- THEN the application keeps it for the first person only

### Requirement: Selection in the preview

The application SHALL show a change of the selection in the preview of a push.
The text of the pull request SHALL also contain it.

#### Scenario: Preview

- GIVEN a new person in the selection
- WHEN the user opens the preview
- THEN the preview shows one change with the name "People in Team Recap"

#### Scenario: Pull request

- GIVEN a new person in the selection
- WHEN the user pushes
- THEN the text of the pull request contains "People in Team Recap"
