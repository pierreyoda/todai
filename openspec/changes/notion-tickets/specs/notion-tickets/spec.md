## ADDED Requirements

### Requirement: Synchronization for each chantier

The application SHALL synchronize the tickets of a linked chantier only after the user starts it.

#### Scenario: Before the start

- WHEN the user links or imports a chantier
- THEN the application creates no ticket

#### Scenario: Start

- WHEN the user starts the synchronization of a chantier
- THEN all its Notion tickets are in the chantier, also the finished tickets

#### Scenario: New ticket in Notion

- GIVEN a synced chantier
- WHEN a person adds a ticket to this chantier in Notion
- THEN the next check creates the ticket in todai without a question

#### Scenario: Unlinked chantier

- WHEN a chantier has no Notion page
- THEN its page does not show the switch

#### Scenario: Failure

- WHEN the application cannot read or write one of the tickets at the start
- THEN it creates none of them and shows the cause

#### Scenario: Titles in the team folder

- GIVEN a workspace that is linked to a team
- WHEN the user opens the start window
- THEN the window shows the number of tickets and tells that the next push shares their titles

### Requirement: Ticket database

The application SHALL let the user confirm the ticket database and its columns one time for each workspace.

#### Scenario: First start

- WHEN the user starts the first synchronization of a workspace
- THEN the window shows the suggested database, columns, and finished statuses

#### Scenario: Second chantier

- GIVEN a workspace with a ticket database
- WHEN the user starts the synchronization of a different chantier
- THEN the window does not ask for the setup again

#### Scenario: More than one relation

- GIVEN a ticket database with two relations to the chantiers
- WHEN the application suggests the column
- THEN it suggests the other side of the relation of the chantiers

#### Scenario: No relation

- WHEN the database of the chantiers has no relation to a ticket database
- THEN the application shows the cause and starts nothing

#### Scenario: Missing column

- WHEN a selected column does not exist in Notion anymore
- THEN the tickets keep their last values and the application asks the user to select a column

### Requirement: Existing tickets

The application SHALL NOT change a regular ticket unless the user selects it.

#### Scenario: Selected ticket

- GIVEN a regular ticket with a link to a page of the chantier
- WHEN the user selects it in the start window
- THEN it becomes the synced ticket and keeps its day, its sprint, its description, and its tags

#### Scenario: Ticket that is not selected

- WHEN the user does not select a regular ticket
- THEN it does not change and the application creates a new ticket for the page

#### Scenario: Completed ticket

- GIVEN a completed regular ticket whose page is not finished in Notion
- WHEN the start window shows this ticket
- THEN the window tells that the ticket becomes incomplete

### Requirement: Read only

The application SHALL NOT change data in Notion.

#### Scenario: Change in todai

- WHEN the user plans, changes, or deletes a synced ticket in todai
- THEN the application sends no change to Notion

### Requirement: Values from Notion

The application SHALL show the title, the progress, and the weight from Notion as read-only.

#### Scenario: New title in Notion

- WHEN a person changes the title of a ticket in Notion
- THEN the next check changes the title in todai

#### Scenario: Values of todai

- WHEN a check changes a synced ticket
- THEN its day, its sprint, its order, its tags, its assignee, and its description do not change

#### Scenario: Weight

- WHEN the weight of a page is a whole number from 1 to 100
- THEN the estimate of the ticket is this number of points

#### Scenario: No weight

- WHEN a page has no weight
- THEN the user can set the estimate in todai

#### Scenario: People

- WHEN the ticket has people in Notion
- THEN its row shows their names and the assignee in todai does not change

#### Scenario: Page of the ticket

- WHEN the user opens a synced ticket
- THEN the application shows a button that opens its page in Notion

#### Scenario: Page of a ticket from the chantier

- WHEN the page of a chantier shows a synced ticket, in the list or on the board
- THEN the ticket has a button that opens its page in Notion
- AND a regular ticket does not have this button

### Requirement: Pull requests from Notion

The application SHALL add to a synced ticket a link to each GitHub pull request of its page in Notion.

#### Scenario: Start

- GIVEN a ticket with two pull requests in the selected column in Notion
- WHEN the user starts the synchronization of its chantier
- THEN the ticket has a link to each of these pull requests on GitHub

#### Scenario: New pull request

- WHEN a person adds a pull request to the page of a synced ticket
- THEN the next check adds its link to the ticket

#### Scenario: Status of a new pull request

- GIVEN a workspace with a connection to GitHub
- WHEN a check adds a link to a pull request to a ticket on the screen
- THEN the application immediately asks GitHub for the status of this pull request

#### Scenario: Link that the user already added

- GIVEN a ticket with a link to a pull request
- WHEN its page in Notion contains the same pull request
- THEN the ticket keeps only one link to it

#### Scenario: Pull request that leaves the page

- GIVEN a link that comes from Notion
- WHEN the page does not contain this pull request anymore
- THEN the next check removes the link and keeps the links that the user added

#### Scenario: More than 25 pull requests

- WHEN the page of a ticket has more than 25 pull requests
- THEN the ticket gets a link to each of them

#### Scenario: Pull request without access

- WHEN the token cannot read a pull request
- THEN the application synchronizes the ticket without this link

#### Scenario: Removal in todai

- WHEN the user opens a synced ticket
- THEN the application shows no button to remove a link that comes from Notion

### Requirement: Progress from Notion

The application SHALL set the progress of a synced ticket only from its status in Notion.

#### Scenario: Finished in Notion

- WHEN the status of a ticket becomes a finished status
- THEN the ticket is complete

#### Scenario: Open again

- WHEN the status of a finished ticket is not a finished status anymore
- THEN the ticket is incomplete

#### Scenario: In progress

- WHEN the status of a ticket is in the "In progress" group
- THEN the ticket is in the "Doing" column

#### Scenario: Checkbox

- WHEN the user selects the checkbox of a synced ticket
- THEN the ticket does not change and the application tells that its status comes from Notion

#### Scenario: Board

- WHEN the user moves a synced ticket to a different column that changes its progress
- THEN the application refuses the move and tells the cause

#### Scenario: Links

- WHEN a regular ticket has a link to a finished page
- THEN the application offers "mark as done" and does not complete the ticket

### Requirement: Checks

The application SHALL refresh the synced tickets while the user looks at them.

#### Scenario: Open the chantier

- GIVEN a last check that is more than 5 minutes old
- WHEN the user opens the page of a synced chantier
- THEN the application asks Notion for the tickets that changed

#### Scenario: Manual refresh

- WHEN the user selects "Refresh"
- THEN the application checks all the tickets of the chantier

#### Scenario: Ticket on a different screen

- WHEN the calendar or a sprint shows a synced ticket
- THEN the application refreshes this ticket as it refreshes links

#### Scenario: Large chantier

- GIVEN a chantier with more than 100 tickets
- WHEN the application does a full check
- THEN it reads all the groups of 100 tickets

#### Scenario: Incomplete check

- WHEN a full check stops before the end
- THEN the application keeps the tickets that it read and removes none

#### Scenario: Notion is not available

- WHEN the application cannot read Notion
- THEN the tickets keep their last values and the page shows the cause

### Requirement: Tickets that leave the chantier

The application SHALL remove a synced ticket only when its page left the chantier or is in the trash.

#### Scenario: Ticket that nobody used

- GIVEN a synced ticket without a day, a sprint, or any other value of todai
- WHEN its page leaves the chantier
- THEN the application deletes the ticket

#### Scenario: Ticket that a person planned

- GIVEN a synced ticket with a day
- WHEN its page leaves the chantier or goes to the trash
- THEN the ticket stays as a regular ticket with its day and its link

#### Scenario: Different synced chantier

- WHEN the page moves to a different synced chantier
- THEN the ticket moves to this chantier and keeps its day and its sprint

#### Scenario: No access

- WHEN the token cannot read the page anymore
- THEN the ticket stays with its last values and the page of the chantier shows a message

#### Scenario: Page that returns

- GIVEN a ticket that the application deleted
- WHEN its page belongs to the chantier again
- THEN the application restores the ticket

### Requirement: Ticket in more than one chantier

The application SHALL keep one ticket for a page that belongs to more than one chantier.

#### Scenario: Two synced chantiers

- GIVEN a ticket in a synced chantier
- WHEN the user starts the synchronization of a second chantier with the same ticket
- THEN the ticket stays in the first chantier and the second one shows where it is

### Requirement: Deleted tickets

The application SHALL NOT create again a synced ticket that the user deleted.

#### Scenario: Next check

- GIVEN a synced ticket that the user deleted
- WHEN the application does a check
- THEN the ticket stays deleted

#### Scenario: Restore

- WHEN the user selects "Restore" on the page of the chantier
- THEN the deleted tickets return with their day and their last values from Notion

### Requirement: Stop

The application SHALL let the user stop the synchronization of a chantier.

#### Scenario: Stop

- WHEN the user stops the synchronization
- THEN the application deletes the synced tickets that nobody used
- AND the other tickets stay in the chantier as regular tickets

#### Scenario: Ticket that the user created

- GIVEN a regular ticket that the user selected at the start
- WHEN the user stops the synchronization
- THEN the ticket stays, even without a value of todai

#### Scenario: Numbers before the stop

- WHEN the user opens the stop window
- THEN the window shows how many tickets go away and how many stay

#### Scenario: Start again

- WHEN the user starts the synchronization again
- THEN the tickets that the stop deleted return

#### Scenario: Link of the chantier

- WHEN the user removes the link of a synced chantier or stops the use of the database
- THEN the application stops the synchronization in the same way

### Requirement: Sort of the tickets

The application SHALL sort the tickets of a chantier in the order of the user, by title, or by status.
The application SHALL apply this sort to the list and to the board.
The application SHALL use one order of the statuses for all the chantiers of the workspace.
The application SHALL follow the order of Notion until the user changes it.

#### Scenario: Sort by title

- WHEN the user sorts the tickets of a chantier by title
- THEN the tickets are in alphabetical order, and the user cannot drag them to change their order

#### Scenario: Sort by status

- WHEN the user sorts the tickets of a chantier by status
- THEN the tickets are in the order of the statuses, and those without a status from Notion come last

#### Scenario: Hidden status

- WHEN the user hides a status and sorts the tickets by status
- THEN its tickets do not appear, and the page shows their number

#### Scenario: All the statuses

- WHEN some statuses are hidden, and the user selects the checkbox for all the statuses
- THEN all the statuses are visible, and a second selection hides them all

#### Scenario: New status in Notion

- WHEN the user changed the order, and Notion then gives a new status
- THEN the new status comes after the status that it follows in Notion

#### Scenario: Return to the order of Notion

- WHEN the user resets the statuses
- THEN all the statuses appear, in the order of Notion
