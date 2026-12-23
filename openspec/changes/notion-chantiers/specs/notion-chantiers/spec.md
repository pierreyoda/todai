## ADDED Requirements

### Requirement: Notion database

The application SHALL let the user select one Notion database for the chantiers of a workspace.

#### Scenario: First setup

- GIVEN a workspace that is connected to Notion
- WHEN the user opens the import window for the first time
- THEN the application asks for the database, the status column, and the finished statuses

#### Scenario: Database that is not in the list

- WHEN the user pastes the address of a database that the token can read
- THEN the application shows this database

#### Scenario: Address of a chantier

- WHEN the user pastes the address of a page of a database that the token can read
- THEN the application shows the database that has this page

#### Scenario: Suggested finished statuses

- GIVEN a "Done when" rule for the selected database
- WHEN the application shows the setup
- THEN the values of this rule are the suggested finished statuses

#### Scenario: No finished status

- WHEN the user selects no finished status
- THEN the application refuses the setup and shows the cause

#### Scenario: Not connected

- WHEN the user selects "Import from Notion" in a workspace without a Notion connection
- THEN the application first asks the user to connect Notion

#### Scenario: Stop the use of the database

- WHEN the user stops the use of the database
- THEN all the linked chantiers become unlinked and keep their names, their notes, and their tickets

### Requirement: Read only

The application SHALL NOT change data in Notion.

#### Scenario: Change in todai

- WHEN the user changes, completes, or deletes a chantier or its tickets in todai
- THEN the application sends no change to Notion

### Requirement: Import

The application SHALL import only the chantiers that the user selects.

#### Scenario: Filters

- WHEN the user filters by status, type, or lead
- THEN the window shows only the pages that match all the filters

#### Scenario: Search

- WHEN the user types a text or pastes the address of a page
- THEN the window shows the pages that match the text and the filters
- AND it then shows, apart, the other pages that match the text

#### Scenario: Import of a page

- WHEN the user imports a page
- THEN the application creates a chantier with the name of the page and the color of its type

#### Scenario: Page that is already in todai

- WHEN a page is already linked to a chantier
- THEN the window shows it as imported and the user cannot select it

#### Scenario: Same name

- GIVEN an unlinked chantier with the same name as a selected page
- WHEN the user accepts the suggested link
- THEN the application links this chantier and keeps its color, its notes, and its tickets

#### Scenario: Deleted chantier

- GIVEN a chantier that the user imported and then deleted
- WHEN the user imports the same page again
- THEN the application restores this chantier with its tickets

#### Scenario: Failure

- WHEN an import cannot write one of the chantiers
- THEN the application imports none of them and shows the cause

#### Scenario: Names in the team folder

- GIVEN a workspace that is linked to a team
- WHEN the user opens the import window
- THEN the window tells that the next push shares the names with the team

### Requirement: Link and unlink a chantier

The application SHALL let the user link a chantier to a Notion page and remove the link.

#### Scenario: Link by address

- WHEN the user pastes the address of a page of the selected database
- THEN the application links the chantier and shows the values from Notion

#### Scenario: Page of a different database

- WHEN the user pastes the address of a page that is not in the selected database
- THEN the application refuses the link and shows the cause

#### Scenario: Page of a different chantier

- WHEN the user pastes the address of a page that is linked to a different chantier
- THEN the application refuses the link and shows this chantier

#### Scenario: Remove the link

- WHEN the user removes the link to Notion
- THEN the chantier keeps its last name and completion, and the user can change them again

### Requirement: Values from Notion

The application SHALL show the values of a linked chantier that come from Notion as read-only.

#### Scenario: Edit window

- WHEN the user edits a linked chantier
- THEN the user can change the color and the notes, but not the name

#### Scenario: New name in Notion

- WHEN a person changes the name of the page in Notion
- THEN the next refresh changes the name in todai

#### Scenario: Values of todai

- WHEN the application refreshes a chantier
- THEN its color, its notes, and its tickets do not change

#### Scenario: Renamed column

- WHEN a person changes the name of a selected column or status in Notion
- THEN the application continues to read it and shows the new name

#### Scenario: Missing status column

- WHEN the status column does not exist in Notion anymore
- THEN the application keeps the last statuses and asks the user to select a column

### Requirement: Refresh

The application SHALL refresh the linked chantiers while the user looks at the chantiers.

#### Scenario: Open the list

- GIVEN a last check that is more than 5 minutes old
- WHEN the user opens the list or the page of a chantier
- THEN the application asks Notion for the pages that changed

#### Scenario: List that stays open

- WHEN the list stays open for 10 minutes after a check
- THEN the application does a new check

#### Scenario: Manual refresh

- WHEN the user selects "Refresh"
- THEN the application checks all the linked chantiers

#### Scenario: Daily check

- GIVEN a last full check that is more than one day old
- WHEN the application does a check
- THEN this check includes all the linked chantiers

#### Scenario: Change of workspace

- WHEN the user changes the workspace during a refresh
- THEN the application drops the result

### Requirement: Completion from Notion

The application SHALL complete a linked chantier when its status is a finished status.

#### Scenario: Finished in Notion

- WHEN the status of a chantier becomes a finished status
- THEN the chantier moves to the "Finished" section

#### Scenario: Incomplete tickets

- WHEN a chantier with incomplete tickets becomes finished
- THEN the tickets do not change and the application shows their number

#### Scenario: Open again

- WHEN the status of a finished chantier is not a finished status anymore
- THEN the chantier is not complete

#### Scenario: No button

- WHEN the user opens a linked chantier
- THEN the page has no button to complete the chantier

### Requirement: Suggestions

The application SHALL suggest the new pages that match the saved filters, if the user permits it.

#### Scenario: New page

- WHEN a refresh finds a page that starts to match the filters
- THEN the list shows a suggestion and does not import the page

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

The application SHALL group the linked chantiers by their status in Notion.

#### Scenario: Order of the sections

- WHEN the user opens the list
- THEN the sections are in the order of the statuses in Notion

#### Scenario: Unlinked chantiers

- WHEN a workspace has linked and unlinked chantiers
- THEN the incomplete unlinked chantiers are in the section "Only in todai"

#### Scenario: Finished chantiers

- WHEN the user opens the list
- THEN the complete chantiers are in one closed section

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

### Requirement: Matching tickets

The application SHALL offer to add the tickets whose Notion page belongs to a chantier.

#### Scenario: Offer

- GIVEN a ticket without a chantier and with a link to a Notion page
- WHEN this page belongs to the chantier in Notion
- THEN the page of the chantier offers to add the ticket

#### Scenario: Accept

- WHEN the user accepts the offer
- THEN the tickets get the chantier and keep their day, their sprint, and their position

#### Scenario: Ticket with a chantier

- WHEN a matching ticket already has a different chantier
- THEN the application does not offer the ticket

#### Scenario: Refuse

- WHEN the user refuses a ticket for a chantier
- THEN the application does not offer it again for this chantier

### Requirement: Notion is not available

The application SHALL keep the last values when it cannot read Notion.

#### Scenario: No connection

- WHEN the application cannot connect to Notion
- THEN the list shows the last values, their time, and a button to try again

#### Scenario: Refused token

- WHEN Notion refuses the token
- THEN the list shows the last values and a link to the integrations

#### Scenario: Page that is not available

- WHEN a full check finds that a linked page is not available
- THEN the application keeps the chantier and offers to remove the link or to delete the chantier

#### Scenario: Page that is available again

- WHEN a page that was not available is available again
- THEN the next full check removes the message
