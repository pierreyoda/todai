## MODIFIED Requirements

### Requirement: Tickets that leave the chantier

The application SHALL remove a synced ticket only in these two cases:

- Its page is in no synced chantier and in no synced sprint.
- Its page is in the trash.

The application SHALL NOT count a sprint that Notion gave to the ticket as a value of todai.

#### Scenario: Ticket that nobody used

- GIVEN a synced ticket without a day, a sprint of the user, or any other value of todai
- WHEN its page leaves the chantier and is in no synced sprint
- THEN the application deletes the ticket

#### Scenario: Ticket that a person planned

- GIVEN a synced ticket with a day
- WHEN its page leaves the chantier and is in no synced sprint, or goes to the trash
- THEN the ticket stays as a regular ticket with its day and its link

#### Scenario: Ticket of a synced sprint

- GIVEN a ticket in a synced chantier and in a synced sprint
- WHEN its page leaves the chantier
- THEN the ticket stays synced in the sprint and gets its new chantier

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

### Requirement: Stop

The application SHALL let the user stop the synchronization of a chantier.

#### Scenario: Stop

- WHEN the user stops the synchronization
- THEN the application deletes the synced tickets that nobody used and that are in no synced sprint
- AND the other tickets stay in the chantier

#### Scenario: Ticket of a synced sprint

- GIVEN a ticket in a synced chantier and in a synced sprint
- WHEN the user stops the synchronization of the chantier
- THEN the ticket stays synced in the sprint and in the chantier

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

The application SHALL sort the tickets in the order of the user, by title, or by status.
The application SHALL offer this sort for a chantier and for a sprint.
The application SHALL apply this sort to the list and to the board.
The application SHALL use one order of the statuses for all the chantiers and all the sprints of the workspace.
The application SHALL follow the order of Notion until the user changes it.

#### Scenario: Sort by title

- WHEN the user sorts the tickets of a chantier or of a sprint by title
- THEN the tickets are in alphabetical order, and the user cannot drag them to change their order

#### Scenario: Sort by status

- WHEN the user sorts the tickets of a chantier or of a sprint by status
- THEN the tickets are in the order of the statuses, and those without a status from Notion come last

#### Scenario: Sort of the sprints and of the chantiers

- WHEN the user changes the sort of a sprint
- THEN the other sprints have the same sort and the sort of the chantiers does not change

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
