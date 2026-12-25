## MODIFIED Requirements

### Requirement: Selection in the preview

The application SHALL show a change of the selection in the preview of a push.
The text of the pull request SHALL also contain it.

#### Scenario: Preview

- GIVEN a new person in the selection
- WHEN the user opens the preview
- THEN the preview shows one change with the name "People in Team"

#### Scenario: Pull request

- GIVEN a new person in the selection
- WHEN the user pushes
- THEN the text of the pull request contains "People in Team"
