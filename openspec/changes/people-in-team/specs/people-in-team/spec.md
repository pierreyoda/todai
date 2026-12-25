## ADDED Requirements

### Requirement: Selection of the team persons

The application SHALL let the user select the people of the team in "Settings › Team".
Sprints, Chantiers, and Team View SHALL use the same selection and the same order.

#### Scenario: People to add

- GIVEN synced tickets with people in Notion
- WHEN the user opens the section "People in Team"
- THEN the section shows the team persons, and then the other people of the tickets

#### Scenario: Add a person

- WHEN the user adds a person
- THEN the person gets the last place in the list, in the rows of people, and in Team View

#### Scenario: Remove a person

- WHEN the user removes a person
- THEN their tickets do not change, and the pages count them in "Others"

#### Scenario: Order with the pointer

- WHEN the user drags a person before a different one
- THEN the rows of people and the columns of the recap have the same order

#### Scenario: Order with the keyboard

- GIVEN the focus on the handle of a person
- WHEN the user presses Alt with an arrow key
- THEN the person moves by one place and keeps the focus

#### Scenario: Search

- WHEN the user types "zoe" in the search field
- THEN the section shows "Zoé Martin"

#### Scenario: Many people to add

- GIVEN 30 people who are not in the selection
- WHEN the user opens the section
- THEN it shows 8 of them, and the search finds the others

#### Scenario: Two people with the same name

- GIVEN two people with the same name in Notion
- WHEN the user adds one of them
- THEN the other one is not in the selection

#### Scenario: New name in Notion

- WHEN a check of the tickets reads a new name for a team person
- THEN all the pages show the new name

#### Scenario: Person without a ticket

- WHEN no ticket has a team person anymore
- THEN the person stays in the selection

#### Scenario: Workspace without a team

- WHEN the workspace has no team
- THEN the section is there, and its text does not speak about a push or about GitHub

#### Scenario: No synced ticket

- WHEN the workspace has no synced ticket
- THEN the section tells that the people come from the tickets in Notion

#### Scenario: Current selection

- GIVEN a workspace with people in Team Recap
- WHEN the user installs the version with this change
- THEN the same people are in the section, in the same order and with the same GitHub accounts

### Requirement: GitHub link

The application SHALL associate a team person with one team member at most.
A team person SHALL NOT need a GitHub account.

#### Scenario: User of the workspace

- GIVEN a workspace with a team, that is connected to Notion
- WHEN the user adds their own name
- THEN the application associates it with their GitHub username, and shows no menu

#### Scenario: Team after the selection

- GIVEN a workspace without a team, whose user is a team person
- WHEN the user creates a team or joins one
- THEN the application associates this person with their GitHub username

#### Scenario: Same name

- GIVEN one team member and one person in Notion with the name "Zoe Martin"
- WHEN the user adds this person
- THEN the application associates the two

#### Scenario: Same name two times

- GIVEN two people in Notion with the name of one team member
- WHEN the user adds one of them
- THEN the application does not associate them and suggests nothing

#### Scenario: Member who joins later

- GIVEN a team person without a GitHub link
- WHEN a team member with the same name joins the team
- THEN the row suggests this member, and does not make the link without the user

#### Scenario: Confirm a suggestion

- WHEN the user clicks on a suggestion
- THEN the application makes the link

#### Scenario: Correction

- WHEN the user selects a different team member for a person
- THEN the application uses this team member and does not change it again

#### Scenario: Member of a different person

- GIVEN a team member who has a link with a person
- WHEN the user opens the menu of a different person
- THEN the menu does not show this member

#### Scenario: No GitHub account

- WHEN the user selects "No GitHub account"
- THEN the link goes away, and this computer does not show the suggestion again

#### Scenario: Member out of the selection

- GIVEN a team member who is the same person as a person in Notion
- WHEN this person is not in the selection
- THEN they are the first of the people to add, with their GitHub username

### Requirement: Tickets of a team person

The application SHALL use one rule on all the pages to tell who has a ticket.

#### Scenario: Synced ticket

- WHEN a team person is one of the people of a ticket in Notion
- THEN the ticket is of this person

#### Scenario: Assignee with a GitHub link

- GIVEN a ticket with an assignee in todai
- WHEN the user links this GitHub account to a team person
- THEN the ticket is of this person on all the pages

#### Scenario: Ticket with two persons

- GIVEN a ticket of two team persons
- WHEN a page counts the tickets
- THEN each person has the ticket, and the total counts it one time

#### Scenario: Regular ticket without a team

- GIVEN a workspace without a team
- WHEN a sprint has a regular ticket
- THEN the ticket is of the user

#### Scenario: Other people

- WHEN all the people of a ticket are out of the selection
- THEN the ticket is in "Others"

#### Scenario: Ticket without a person

- WHEN a ticket has no person in Notion and no assignee, in a workspace with a team
- THEN the ticket is in "Nobody"

#### Scenario: Unknown people

- GIVEN a synced ticket that a pull added, and that no check read
- WHEN a page shows the ticket
- THEN the ticket is in "Not known yet", and not in "Nobody"

### Requirement: Team View

The page "Team View" SHALL have a tab for the recap and a tab for the Constellation.

#### Scenario: Tabs

- WHEN the user opens the tab "Constellation"
- THEN the drawing uses all the space below the title of the page

#### Scenario: Next visit

- GIVEN a user who opened the tab "Constellation"
- WHEN the user opens Team View again
- THEN the page shows the Constellation

#### Scenario: Large window

- WHEN the user makes the window larger
- THEN the drawing, its persons, and its labels become larger

#### Scenario: No sprint

- GIVEN a workspace with team persons and without a sprint
- WHEN the user opens the tab "Constellation"
- THEN the drawing contains the tickets of the chantiers

### Requirement: Constellation

The application SHALL draw the team persons, their chantiers, and the lines between them.

#### Scenario: Line

- WHEN a person has tickets of a chantier
- THEN a line goes from the person to the chantier, and it is thicker with more tickets

#### Scenario: Progress of a chantier

- WHEN a chantier is in the drawing
- THEN its ring shows the completed, almost done, in progress, and cancelled tickets of all the chantier
- AND each part has the same style as in the bar of the chantier

#### Scenario: Sprint

- WHEN the user selects the sprint in the switch
- THEN the drawing contains only the tickets of this sprint

#### Scenario: Chantiers

- WHEN the user selects "Chantiers" in the switch
- THEN the drawing contains the tickets of the chantiers, with a sprint or without a sprint

#### Scenario: GitHub link in the drawing

- WHEN the user links a person to a GitHub account
- THEN the ring of this person becomes full, and it gets the GitHub mark

#### Scenario: Many chantiers

- GIVEN a sprint with tickets of 71 chantiers
- WHEN the user opens the Constellation
- THEN the drawing has 8 chantiers and the label "Other chantiers"

#### Scenario: Dismissed chantier

- GIVEN a chantier that the user dismissed
- WHEN a person has tickets of this chantier
- THEN these tickets are in "Other chantiers"

#### Scenario: Many people

- GIVEN 15 team persons
- WHEN the user opens the Constellation
- THEN the drawing has the first 12 persons, and its text tells that 3 persons are not shown

#### Scenario: Person without a ticket in the drawing

- WHEN a team person has no ticket in the drawing
- THEN the person is there, without a line

#### Scenario: Empty selection

- WHEN the selection has no person
- THEN Team View shows no drawing, and asks the user to choose people

### Requirement: Interaction with the Constellation

The application SHALL highlight a person or a chantier of the drawing with its lines.

#### Scenario: Pointer on a person

- WHEN the pointer is on a person
- THEN the other persons, lines, and chantiers fade
- AND the text below the drawing gives the name, the tickets, and the chantiers of this person

#### Scenario: Pointer on a chantier

- WHEN the pointer is on a chantier
- THEN only the persons of this chantier stay bright
- AND the text below the drawing gives the progress of the chantier, with the style of each part of its ring

#### Scenario: Click

- WHEN the user clicks on a person
- THEN the highlight stays without the pointer, until a second click or Escape

#### Scenario: Click on a chantier

- WHEN the user clicks on a chantier, for the tickets of the sprint or of the chantiers
- THEN the application opens the page of this chantier

#### Scenario: Click on "Other chantiers"

- GIVEN the label "Other chantiers", which has no page
- WHEN the user clicks on it
- THEN its highlight stays, as for a person

#### Scenario: Keyboard

- WHEN the focus goes to a person or a chantier
- THEN the drawing highlights it, and Enter operates as a click

#### Scenario: Screen reader

- WHEN a screen reader reads the drawing
- THEN it gives the name and the number of tickets of each person and of each chantier

### Requirement: Motion of the Constellation

The application SHALL animate the drawing only when the user can see it.

#### Scenario: New person

- WHEN the user adds a person
- THEN the person appears with an animation, and the others move smoothly to their new places

#### Scenario: Completed tickets

- WHEN a person has completed tickets of a chantier
- THEN lights move along their line, 5 at most

#### Scenario: Drawing out of view

- WHEN the user scrolls past the drawing, or hides the window
- THEN the animation stops

#### Scenario: Reduced motion

- GIVEN the system asks for reduced motion
- WHEN the user opens the Constellation
- THEN the drawing is complete, and nothing moves

### Requirement: Row of people

The application SHALL show a row of people on the pages of the sprints and of the chantiers.
The list of the chantiers SHALL also have this row.

#### Scenario: Person

- WHEN a team person has tickets on the page
- THEN the row shows their avatar, their name, their progress, and their completed tickets

#### Scenario: Person without a ticket on the page

- WHEN a team person has no ticket on the page and is not pressed
- THEN the row does not show them

#### Scenario: Other groups

- WHEN the page has tickets of "Others", "Nobody", or "Not known yet"
- THEN the row shows these groups after the persons

#### Scenario: User out of the selection

- GIVEN a user who is not in the selection
- WHEN they have tickets on the page
- THEN the row shows them first, and "Others" does not count their tickets

#### Scenario: Nobody selected

- WHEN the selection has no person
- THEN the row has the button "Choose people", which opens the section in the settings

#### Scenario: List and board

- WHEN the user changes from the list to the board
- THEN the row and the pressed persons stay the same

#### Scenario: Large sprint

- GIVEN a sprint with 1,000 tickets and 35 people
- WHEN the user presses a person
- THEN the page shows their tickets in less than 0.2 seconds

### Requirement: Filter by person

The application SHALL show only the tickets of the pressed persons.

#### Scenario: Press a person

- WHEN the user presses a person on the page of a sprint or of a chantier
- THEN the page shows only the tickets of this person, and the header shows their name

#### Scenario: Two persons

- WHEN the user presses two persons
- THEN the page shows the tickets of the first one and of the second one

#### Scenario: Clear

- WHEN the user clicks on the button to clear in the header
- THEN the page shows all the tickets

#### Scenario: Other page

- GIVEN a person pressed in a sprint
- WHEN the user opens a chantier or the list of the chantiers
- THEN the same person is pressed

#### Scenario: Next visit

- WHEN the user starts todai again
- THEN the same persons are pressed in this workspace, on this computer only

#### Scenario: Filter "Mine" before this change

- GIVEN a computer with the filter "Mine"
- WHEN the user installs the version with this change
- THEN the user is pressed

#### Scenario: Pressed person without a ticket

- WHEN a pressed person has no ticket on the page
- THEN the row shows them, and the page tells that they have no ticket here

#### Scenario: Removed person

- WHEN the user removes a pressed person from the selection
- THEN this person is not pressed anymore

#### Scenario: Other pages

- WHEN the user opens a day, the backlog, or the calendar
- THEN the pressed persons have no effect

### Requirement: Progress of the pressed persons

The application SHALL highlight the portion of the pressed persons in the progress of the page.

#### Scenario: Bar of a sprint

- WHEN a person is pressed in a sprint
- THEN each part of the bar keeps its size, and only the portion of this person stays bright

#### Scenario: Donut of a chantier

- WHEN a person is pressed in a chantier
- THEN each part of the donut keeps its size, and only the portion of this person stays bright

#### Scenario: Numbers

- WHEN a person is pressed
- THEN a line gives their name, their percentage, and their number of completed tickets

#### Scenario: Pointer on a ticket

- GIVEN a pressed person in a chantier
- WHEN the user points at one of their tickets
- THEN the light of the ticket is in the bright portion of the donut

#### Scenario: Reduced motion of the progress

- GIVEN the system asks for reduced motion
- WHEN the user presses a person
- THEN the progress shows the result immediately

### Requirement: People of a chantier

The application SHALL show the team persons of each chantier in the list of the chantiers.

#### Scenario: Avatars

- GIVEN a chantier with tickets of 6 team persons
- WHEN the user opens the list of the chantiers
- THEN the chantier shows 4 avatars and "+2"

#### Scenario: Pressed person

- WHEN the user presses a person
- THEN the chantiers without a ticket of this person fade, and the user can still open them
- AND the other chantiers show how many of their tickets are of this person

#### Scenario: Dismissed chantiers

- WHEN the list has dismissed chantiers
- THEN the row of people does not count their tickets

### Requirement: Color of a person

The application SHALL give a person of the team the same color on all the pages.
The application SHALL give a different color to each person, until all the colors are in use.

#### Scenario: Small team

- WHEN the team has 10 persons or fewer
- THEN each person has a different color
- AND no person has the accent color, except the user

#### Scenario: Person out of the team

- WHEN the application shows a person who is not in the team
- THEN this person is gray

#### Scenario: New order

- WHEN the user changes the order of the persons
- THEN their colors do not change

#### Scenario: Two computers

- WHEN a teammate opens the same team
- THEN each person has the same color, except the accent color of each user

#### Scenario: Same color for two persons

- WHEN the team has more than 10 persons, and two persons have the same color
- THEN their initials and their names identify them
