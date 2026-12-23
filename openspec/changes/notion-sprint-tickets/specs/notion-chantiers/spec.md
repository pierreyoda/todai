## MODIFIED Requirements

### Requirement: Suggestions

The application SHALL suggest the new pages that match the saved filters, if the user permits it.

#### Scenario: New page

- WHEN a refresh finds a page that starts to match the filters
- THEN the list shows a suggestion and does not import the page

#### Scenario: Chantier that a sprint added

- GIVEN a chantier in the section "From the sprints" that the user did not see in the import window
- WHEN its page matches the filters
- THEN the list suggests it, and its import moves it to the chantiers of the user

#### Scenario: Page that the user already saw

- GIVEN a page that the user did not select in the import window
- WHEN the application does a check
- THEN the application does not suggest this page

#### Scenario: Dismiss

- WHEN the user dismisses a suggestion
- THEN the application does not suggest the same page again

#### Scenario: Suggestions off

- WHEN the user did not permit suggestions
- THEN the application shows none

### Requirement: List by status

The application SHALL group the linked chantiers of the user by their status in Notion.
The application SHALL show the chantiers that a sprint added in one closed section after the other sections.

#### Scenario: Order of the sections

- WHEN the user opens the list
- THEN the sections are in the order of the statuses in Notion

#### Scenario: Unlinked chantiers

- WHEN a workspace has linked and unlinked chantiers
- THEN the incomplete unlinked chantiers are in the section "Only in todai"

#### Scenario: Finished chantiers

- WHEN the user opens the list
- THEN the complete chantiers of the user are in one closed section

#### Scenario: Chantiers that a sprint added

- WHEN a workspace has chantiers that a sprint added
- THEN they are only in the section "From the sprints", with the incomplete ones first

#### Scenario: Late chantier

- WHEN the due day of an incomplete chantier is in the past
- THEN the row shows that the chantier is late

#### Scenario: Tickets in progress

- WHEN a chantier has tickets that are started and not complete
- THEN its progress bar shows them with stripes, after the completed tickets
- AND the text gives their number

#### Scenario: Workspace without a database

- WHEN a workspace has no Notion database
- THEN the list has the sections "In progress" and "Completed"
