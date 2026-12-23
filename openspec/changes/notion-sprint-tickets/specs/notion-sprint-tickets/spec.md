## ADDED Requirements

### Requirement: Synchronization for each sprint

The application SHALL synchronize the tickets of a linked sprint only after the user starts it.

#### Scenario: Before the start

- WHEN a sprint arrives from Notion
- THEN the application creates no ticket for it

#### Scenario: Start

- WHEN the user starts the synchronization of a sprint
- THEN all its Notion tickets are in todai, for all the people, also the finished tickets

#### Scenario: New ticket in Notion

- GIVEN a synced sprint
- WHEN a person adds a ticket to this sprint in Notion
- THEN the next check creates the ticket in todai without a question

#### Scenario: Own sprint

- WHEN a sprint has no Notion page
- THEN its page does not show the switch

#### Scenario: Failure

- WHEN the application cannot read or write one of the tickets at the start
- THEN it creates no ticket and no chantier, and shows the cause

### Requirement: Start window of a sprint

The application SHALL show the result of the start before the user confirms.

#### Scenario: Numbers

- WHEN the user opens the start window
- THEN the window shows the number of tickets, of finished tickets, and of tickets of the user
- AND it shows the number of chantiers to add

#### Scenario: Tickets of a different sprint

- GIVEN a synced ticket that is in a different sprint in todai
- WHEN Notion has it in the sprint to synchronize
- THEN the window counts it in the tickets that move

#### Scenario: Regular ticket

- GIVEN a regular ticket with a link to a page of the sprint
- WHEN the user selects it in the window
- THEN it becomes the synced ticket and keeps its day, its description, and its tags

#### Scenario: Regular ticket with links to two pages

- GIVEN a regular ticket with links to two pages of the sprint
- WHEN the window opens
- THEN it shows this ticket one time for each page, and the user can select only one of them

#### Scenario: First synchronization of the workspace

- WHEN the workspace has no ticket database
- THEN the window first asks the user to confirm the ticket database

#### Scenario: No relation to the sprints

- WHEN the ticket database has no relation to the sprint database
- THEN the window shows the cause and starts nothing

#### Scenario: Titles in the team folder

- GIVEN a workspace that is linked to a team
- WHEN the user opens the start window
- THEN the window tells that the next push shares the titles, with the number of files

### Requirement: Sprint of a synced ticket

The application SHALL put a ticket in one of the synced sprints that its page belongs to in Notion.
The application SHALL use the current sprint first, then the next one, then the last one that ended.

#### Scenario: Current sprint and next sprint

- GIVEN two synced sprints, and one of them is current
- WHEN the page of a ticket belongs to the two sprints
- THEN the ticket is in the current sprint

#### Scenario: Sprint that is not synced

- GIVEN a ticket in the current synced sprint
- WHEN its page also gets a sprint that is not synced
- THEN the ticket stays in its sprint

#### Scenario: Incomplete ticket that continues

- GIVEN an incomplete ticket whose page belongs to a sprint that ended and to the next synced sprint
- WHEN the application does the first check after the end
- THEN the ticket goes to the next sprint and keeps its day, its order, and its tags

#### Scenario: Finished ticket

- GIVEN a complete ticket in a synced sprint
- WHEN its page also gets a later synced sprint
- THEN the ticket stays in its sprint

#### Scenario: Ended sprint

- GIVEN a ticket that the user moved from an ended sprint to a different sprint
- WHEN the user refreshes the ended sprint
- THEN the ticket stays where the user put it

#### Scenario: Sprint that the user selected

- GIVEN a synced ticket in an own sprint
- WHEN its page belongs to no synced sprint
- THEN the ticket stays in the own sprint

### Requirement: Read-only sprint

The application SHALL keep the sprint of a ticket read-only when Notion gave this sprint.
After the end of this sprint, the application SHALL let the user change it.

#### Scenario: Current sprint

- WHEN the user opens a ticket that Notion put in the current synced sprint
- THEN its sprint is read-only and the application tells the cause

#### Scenario: After the end

- GIVEN an incomplete ticket in a synced sprint that ended
- WHEN the user selects a different sprint
- THEN the ticket goes to this sprint

#### Scenario: Other tickets in a synced sprint

- WHEN the user puts a regular ticket in a synced sprint
- THEN the checks do not move this ticket

### Requirement: Tickets that continue

The application SHALL show in an ended sprint how many of its Notion tickets are in a later sprint.

#### Scenario: Ended sprint

- GIVEN 24 tickets that went from an ended synced sprint to the next one
- WHEN the user opens the page of the ended sprint
- THEN the page shows that 24 tickets continue in a later sprint

#### Scenario: No ticket

- WHEN no ticket went to a later sprint
- THEN the page does not show this line

### Requirement: Chantiers of the tickets

The application SHALL put each ticket of a synced sprint in one of its chantiers in Notion.
The application SHALL add this chantier if it is not in todai.

#### Scenario: Synced chantier

- WHEN the page of a ticket belongs to a synced chantier and to a different chantier
- THEN the ticket is in the synced chantier

#### Scenario: Linked chantier that is not synced

- WHEN the page of a ticket belongs to a linked chantier of the user
- THEN the ticket is in this chantier and its synchronization stays off

#### Scenario: Better chantier

- GIVEN a ticket in a chantier that a sprint added
- WHEN the user starts the synchronization of a different chantier of the same page
- THEN the ticket goes to the synced chantier

#### Scenario: Unknown chantier

- WHEN no chantier of the page is in todai
- THEN the application adds the first one with its name, its color, and its completion

#### Scenario: No chantier

- WHEN the page has no chantier
- THEN the ticket has no chantier

#### Scenario: Chantier that the user deleted

- GIVEN a chantier that the user deleted or unlinked
- WHEN a ticket of the sprint belongs only to this chantier
- THEN the application does not add it again and the ticket has no chantier

#### Scenario: Chantier without access

- WHEN the token cannot read the page of a chantier
- THEN the ticket arrives without this chantier

### Requirement: Added chantiers

The application SHALL keep the chantiers that a sprint added apart from the chantiers of the user.

#### Scenario: List

- WHEN the user opens the list of the chantiers
- THEN the added chantiers are in the closed section "From the sprints"

#### Scenario: Chantiers of one lead

- GIVEN added chantiers with a lead in Notion
- WHEN the user selects a person in the section "From the sprints"
- THEN the section shows only the chantiers that this person leads, and their number

#### Scenario: Menu

- WHEN the user selects the chantier of a regular ticket
- THEN the added chantiers come after the chantiers of the user

#### Scenario: Move to the chantiers of the user

- WHEN the user selects "Move to my chantiers", imports the chantier, starts its synchronization, or changes its notes
- THEN the chantier is with the chantiers of the user

#### Scenario: Move from the list

- WHEN the user selects "Move to my chantiers" on a row of the section "From the sprints"
- THEN the row goes to the section of its status, and the list stays open

#### Scenario: Selection

- GIVEN the section "From the sprints" with a selected chantier
- WHEN the user holds Shift and clicks on a different row
- THEN the application selects the two chantiers and all the chantiers between them

#### Scenario: Actions on the selection

- GIVEN some selected chantiers in the section "From the sprints"
- WHEN the user selects "Move to my chantiers" or "Dismiss" in the bar
- THEN the application does the action on all the selected chantiers, and the list stays open

#### Scenario: Empty chantier

- GIVEN an added chantier without notes
- WHEN a full check or a stop leaves it without a ticket
- THEN the application deletes the chantier

#### Scenario: Chantier that returns

- GIVEN an added chantier that the application deleted
- WHEN a ticket of a synced sprint belongs to it
- THEN the application restores the chantier

### Requirement: Dismissed chantiers

The application SHALL let the user dismiss the chantiers that a sprint added, and restore them.

#### Scenario: Dismiss

- WHEN the user dismisses an added chantier
- THEN the chantier is not in the lists and in the menus
- AND its tickets keep it

#### Scenario: Undo

- WHEN the user selects "Undo" in the message after a dismissal
- THEN the chantiers are in the section "From the sprints" again

#### Scenario: Restore

- GIVEN a dismissed chantier
- WHEN the user opens the dismissed chantiers below the section and selects "Restore"
- THEN the chantier is in the section "From the sprints" again

#### Scenario: Next check

- GIVEN a dismissed chantier
- WHEN a check of the sprint finds a ticket of this chantier
- THEN the chantier stays dismissed

#### Scenario: Push to the team

- GIVEN a dismissed chantier
- WHEN the user pushes
- THEN the push has no new file, no change, and no deletion of this chantier
- AND the tickets of the chantier are in the push

#### Scenario: Chantiers in a push

- GIVEN active, completed, and dismissed chantiers that are not in the team folder
- WHEN the user pushes
- THEN the push has the active chantiers and the completed chantiers, and not the dismissed chantiers

#### Scenario: Pull from the team

- GIVEN a dismissed chantier that a teammate changed
- WHEN the user pulls
- THEN the application updates the chantier, and the chantier stays dismissed

### Requirement: Checks of a synced sprint

The application SHALL refresh the tickets of a synced sprint while the user looks at its page.

#### Scenario: Open the sprint

- GIVEN a last check that is more than 5 minutes old
- WHEN the user opens the page of a synced sprint
- THEN the application asks Notion for the tickets that changed

#### Scenario: Manual refresh

- WHEN the user selects "Refresh"
- THEN the application checks all the tickets of the sprint

#### Scenario: Start of a sprint

- WHEN the user opens a synced sprint for the first time after its start day
- THEN the application checks all its tickets

#### Scenario: Ended sprint

- GIVEN an ended sprint with one full check after its end
- WHEN the user opens its page
- THEN the application asks Notion for nothing and the page tells it

#### Scenario: Incomplete check

- WHEN a full check stops before the end
- THEN the application keeps the tickets that it read and removes none

#### Scenario: Notion is not available

- WHEN the application cannot read Notion
- THEN the tickets keep their last values and the page shows the cause

### Requirement: Tickets that leave the sprint

The application SHALL keep a ticket synced while its page belongs to a synced sprint or to a synced chantier.

#### Scenario: Ticket of a synced chantier

- GIVEN a ticket that Notion put in a synced sprint
- WHEN its page leaves the sprint but belongs to a synced chantier
- THEN the ticket stays in the chantier, without a sprint

#### Scenario: Ticket that nobody used

- WHEN the page of a ticket without a value of todai leaves all the synced sprints and chantiers
- THEN the application deletes the ticket

#### Scenario: Ticket that a person planned

- GIVEN a synced ticket with a day
- WHEN its page leaves all the synced sprints and chantiers
- THEN the ticket stays as a regular ticket with its day and its link

#### Scenario: No access

- WHEN the token cannot read the page anymore
- THEN the ticket stays with its last values and the page of the sprint shows a message

#### Scenario: Ticket that the user deleted

- GIVEN a synced ticket that the user deleted
- WHEN the application does a check
- THEN the ticket stays deleted and the page of the sprint offers to restore it

### Requirement: Stop of a synced sprint

The application SHALL let the user stop the synchronization of a sprint.

#### Scenario: Numbers before the stop

- WHEN the user opens the stop window
- THEN the window shows how many tickets go away, become regular, and stay synced

#### Scenario: Stop

- WHEN the user stops the synchronization
- THEN the application deletes the tickets that nobody used and that are in no synced chantier
- AND the other tickets stay in the sprint

#### Scenario: Start again

- WHEN the user starts the synchronization again
- THEN the tickets and the chantiers that the stop deleted return

#### Scenario: Sprint database

- WHEN the user stops the use of the sprint database or selects a different ticket database
- THEN the application stops the synchronization of all the sprints in the same way

### Requirement: Next sprint

The application SHALL offer to synchronize the next sprint at the end of a synced sprint.

#### Scenario: Last day

- GIVEN a synced sprint and a next sprint that is not synced
- WHEN the last day of the synced sprint starts
- THEN the page of the sprints offers to synchronize the next sprint

#### Scenario: Refuse

- WHEN the user selects "Not now"
- THEN the application does not offer this sprint again and the switch stays available

#### Scenario: No start without the user

- WHEN a synced sprint ends
- THEN the application does not start the synchronization of the next sprint

### Requirement: Page of a sprint with many tickets

The application SHALL let the user see only their tickets in a sprint.

#### Scenario: Filter

- GIVEN a sprint with tickets of different people
- WHEN the user selects "Mine"
- THEN the page shows the regular tickets and the synced tickets of the user

#### Scenario: Sprint without synced tickets

- WHEN a sprint has only regular tickets
- THEN the page does not show the filter

#### Scenario: Order

- WHEN the user selects "Mine"
- THEN the user cannot drag the tickets to change their order, as with the other filters

#### Scenario: Progress

- WHEN the user selects "Mine"
- THEN the page shows the progress of these tickets and the progress of all the tickets

#### Scenario: Choice

- WHEN the user opens a different sprint
- THEN the filter has the last value that the user selected on this computer

#### Scenario: Long list

- WHEN a list or a column of the board has more than 50 tickets
- THEN the page shows 50 tickets and "Show more"

### Requirement: No change of the tickets of a sprint in Notion

The application SHALL NOT change data in Notion.

#### Scenario: Change in todai

- WHEN the user plans, moves, or deletes a ticket of a synced sprint in todai
- THEN the application sends no change to Notion
