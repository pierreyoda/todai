## ADDED Requirements

### Requirement: Selection of the people

The application SHALL let the user select the people of Team Recap in "Settings › Team".

#### Scenario: List

- GIVEN synced tickets with people in Notion
- WHEN the user opens the section "People in Team Recap"
- THEN the section shows each of these people with their number of tickets

#### Scenario: Select a person

- WHEN the user selects a person
- THEN the person gets the last column of Team Recap

#### Scenario: Remove a person

- WHEN the user removes a person from the selection
- THEN Team Recap does not show their column, and their tickets do not change

#### Scenario: Order

- WHEN the user moves a person before a different one
- THEN the columns of Team Recap have the same order

#### Scenario: Search

- WHEN the user types "zoe" in the search field
- THEN the list shows "Zoé Martin"

#### Scenario: Two people with the same name

- GIVEN two people with the same name in Notion
- WHEN the user selects one of them
- THEN the other one is not in the selection

#### Scenario: New name in Notion

- GIVEN a recap person
- WHEN a check of the tickets reads a new name for this person
- THEN Team Recap shows the new name

#### Scenario: Person without a ticket

- GIVEN a recap person
- WHEN no ticket has this person anymore
- THEN the person stays in the selection

#### Scenario: Workspace without a team

- WHEN the workspace has no team
- THEN the section is there, and its text does not speak about a push

#### Scenario: No synced ticket

- WHEN the workspace has no synced ticket
- THEN the section tells that the people come from the tickets in Notion

### Requirement: Same person on GitHub

The application SHALL associate a recap person with one team member at most.

#### Scenario: User of the workspace

- GIVEN a workspace with a team, that is connected to Notion
- WHEN the user selects their own name
- THEN the application associates it with their GitHub username

#### Scenario: Team after the selection

- GIVEN a workspace without a team, whose user is a recap person
- WHEN the user creates a team or joins one
- THEN the application associates this person with their GitHub username

#### Scenario: Same name

- GIVEN one team member and one person in Notion with the name "Zoe Martin"
- WHEN the user selects this person
- THEN the application associates the two

#### Scenario: Same name two times

- GIVEN two people in Notion with the name of one team member
- WHEN the user selects one of them
- THEN the application does not associate them

#### Scenario: Correction

- WHEN the user selects a different team member for a recap person
- THEN the application uses this team member and does not change it again

#### Scenario: Member out of the recap

- GIVEN a team member who is the same person as a person in Notion
- WHEN this person is not in the selection
- THEN the section shows their name and the button "Add"

### Requirement: Sprint of the page

The application SHALL show the tickets of one sprint in Team Recap.

#### Scenario: Open the page

- WHEN the user opens Team Recap from the side panel
- THEN the page shows the current sprint

#### Scenario: No current sprint

- WHEN no sprint is current
- THEN the page shows the next sprint, or the last ended sprint if there is no next one

#### Scenario: Different sprint

- WHEN the user selects a different sprint
- THEN the page shows its tickets, and keeps this sprint until the user closes the application

#### Scenario: Refresh

- GIVEN a synced sprint with a last check that is more than 5 minutes old
- WHEN the user opens Team Recap
- THEN the application asks Notion for the tickets that changed

#### Scenario: Sprint that is not synced

- WHEN the user selects a linked sprint that is not synced
- THEN the page offers to synchronize its tickets, and starts nothing without the user

#### Scenario: Notion is not available

- WHEN the application cannot read Notion
- THEN the page shows the last known tickets and the cause

### Requirement: Columns

The application SHALL show one column for each recap person, in the order of the selection.

#### Scenario: Ticket of a person

- GIVEN a synced ticket of the sprint
- WHEN one of its people in Notion is a recap person
- THEN the ticket is in the column of this person

#### Scenario: Ticket with two people

- GIVEN a ticket with two recap people
- WHEN the page shows the sprint
- THEN the ticket is in the two columns
- AND the total of the page counts it one time

#### Scenario: Assignee in todai

- GIVEN a ticket with an assignee who is the same person as a recap person
- WHEN the page shows the sprint
- THEN the ticket is in the column of this person, one time

#### Scenario: Ticket without a person

- WHEN a ticket has no person in Notion and no assignee
- THEN it is in the column "Nobody", after the other columns

#### Scenario: No ticket without a person

- WHEN each ticket of the sprint has a person
- THEN the page does not show the column "Nobody"

#### Scenario: Regular ticket without a team

- GIVEN a workspace without a team, whose user is a recap person
- WHEN the sprint has a regular ticket
- THEN the ticket is in the column of the user

#### Scenario: People out of the recap

- GIVEN tickets whose people are not recap people
- WHEN the page shows the sprint
- THEN the page shows the number of these tickets, with a link to the selection
- AND the total does not count them

#### Scenario: Unknown people

- GIVEN a synced ticket that a pull added, and that no check read
- WHEN the page shows the sprint
- THEN the page counts it in the tickets with unknown people, and not in "Nobody"

#### Scenario: Person without a ticket in the sprint

- WHEN a recap person has no ticket in the sprint
- THEN their column stays, with the text "Nothing in this sprint"

### Requirement: Layout by chantier

The application SHALL group the tickets of each person by chantier.

#### Scenario: Card

- WHEN a person has tickets of a chantier in the sprint
- THEN their column has one card for this chantier
- AND its progress contains only the tickets of this person in this sprint

#### Scenario: Same chantier

- GIVEN a chantier with tickets of three recap people in the sprint
- WHEN the page shows the card of one of them
- THEN the card shows the two other people

#### Scenario: Late chantier

- WHEN the due day of an incomplete chantier is before today
- THEN its cards show this day as late

#### Scenario: No chantier

- WHEN a person has tickets without a chantier
- THEN these tickets are in the card "No chantier"

#### Scenario: Dismissed chantier

- GIVEN a chantier that the user dismissed
- WHEN a person has tickets of this chantier in the sprint
- THEN the column shows it after the other chantiers, on one line with its number of tickets

#### Scenario: Finished chantiers

- WHEN all the tickets of a person in some chantiers are complete
- THEN the column shows one line with the number of these chantiers, and opens them on a click

#### Scenario: Ticket in the progress

- WHEN the pointer is on a ticket of a card, or the ticket has the focus
- THEN the progress of the card highlights the portion of this ticket

#### Scenario: Many tickets in progress

- WHEN a card has more than two tickets in progress
- THEN it shows two of them, and the user can open the others

### Requirement: Layout by status

The application SHALL group the tickets of each person by status when the user selects "By status".

#### Scenario: Groups

- WHEN the user selects "By status"
- THEN each column has the groups "In progress", "To do", and "Done"
- AND each ticket shows its chantier

#### Scenario: Done

- WHEN the layout opens
- THEN the group "Done" shows only its number of tickets

#### Scenario: Long group

- WHEN a group has more than 10 tickets
- THEN it shows 10 tickets and the number of the others, for example "Show 13 more"

### Requirement: Grid

The application SHALL show the chantiers and the people in one grid when the user selects "Grid".

#### Scenario: Cell

- WHEN a person has tickets of a chantier in the sprint
- THEN the cell of the two shows their progress

#### Scenario: Shared chantiers

- WHEN the grid opens
- THEN the own chantiers come first, and those with the most people come before the others

#### Scenario: Dismissed chantiers

- WHEN the sprint has tickets of dismissed chantiers
- THEN the grid shows one line with the number of these chantiers, and opens their rows on a click

#### Scenario: Scroll

- WHEN the user scrolls the grid
- THEN the names of the people and of the chantiers stay visible

### Requirement: Selection of a chantier

The application SHALL show the cards of one chantier in all the columns when the user selects it.

#### Scenario: Pointer

- WHEN the pointer is on a card
- THEN the cards of the other chantiers fade in all the columns

#### Scenario: Click

- WHEN the user selects a card
- THEN the selection stays without the pointer
- AND the page shows the name of the chantier, its people, "Open", and "Clear"

#### Scenario: Keyboard

- GIVEN a selected chantier
- WHEN the user presses Escape
- THEN the page shows all the cards as before

### Requirement: Filter of Team Recap

The application SHALL let the user show only the tickets in progress.

#### Scenario: Only in progress

- WHEN the user selects "Only in progress"
- THEN the columns and the grid show only the chantiers and the tickets in progress
- AND the total of the page does not change

#### Scenario: Next visit

- WHEN the user opens the page again
- THEN the page has the last layout and the last filter of this computer

### Requirement: First visit

The application SHALL tell the user what is missing when Team Recap has nothing to show.

#### Scenario: Nobody selected

- WHEN the selection has no person
- THEN the page shows "Choose people", which opens the section in the settings

#### Scenario: No connection to Notion

- GIVEN a pull that added the selection and the synced tickets
- WHEN the workspace is not connected to Notion
- THEN the page asks the user to connect it

#### Scenario: No column for the people

- WHEN the setup of the ticket database has no column for the people
- THEN the page shows this cause

### Requirement: Read-only recap

The application SHALL NOT change a ticket or data in Notion from Team Recap.

#### Scenario: Drag

- WHEN the user tries to drag a ticket or a card
- THEN nothing moves

#### Scenario: Open a ticket

- WHEN the user clicks on a ticket
- THEN the window of the ticket opens, with the same rules as on the other pages

### Requirement: Speed of Team Recap

The application SHALL show a sprint with 1,000 tickets and 35 people in less than 0.5 seconds.

#### Scenario: Large sprint

- GIVEN a sprint with 1,000 tickets, 35 recap people, and 100 chantiers
- WHEN the user opens the page or changes the layout
- THEN the page shows the result in less than 0.5 seconds
