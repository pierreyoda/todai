## ADDED Requirements

### Requirement: Page "Gantt"

The application SHALL show the page "Gantt" for the active workspace. The page SHALL only read data.

#### Scenario: Open the page

- WHEN the user selects "Gantt" in the side panel or in the command palette
- THEN the page shows the sprints, then one row for each chantier that is not complete
- AND the tickets of the chantiers are not visible

#### Scenario: No request to other services

- WHEN the user opens the page
- THEN todai shows the data of the workspace, and sends no request to Notion or GitHub

#### Scenario: Change of a ticket

- GIVEN the page is open
- WHEN the user changes a ticket in its window, or todai gets new data
- THEN the bars show the change without a new selection of the page

#### Scenario: Dismissed chantier

- GIVEN the user dismissed a chantier
- WHEN the user opens the page
- THEN the page does not show this chantier or its tickets

### Requirement: Bar of a sprint

The application SHALL show each sprint from its first day to its last day. The two days are in the bar.

#### Scenario: Sprint in the period

- GIVEN a sprint from 4 January to 17 January
- WHEN the period contains these days
- THEN its bar starts at the start of 4 January, and ends at the end of 17 January

#### Scenario: Sprints on the same days

- WHEN two sprints have one or more days in common
- THEN the page shows them on separate rows

#### Scenario: Open a sprint

- WHEN the user selects the bar of a sprint
- THEN todai opens the page of this sprint

### Requirement: Bar of a ticket that is not started

The application SHALL show a ticket that is not started on its planned days.
The planned days are its day, or else the days of its sprint.

#### Scenario: Ticket with a day

- GIVEN a ticket with the day 6 January, in a sprint from 4 January to 17 January
- WHEN the user expands its chantier
- THEN its bar has only the day 6 January

#### Scenario: Ticket with a sprint only

- GIVEN a ticket without a day, in a sprint from 4 January to 17 January
- WHEN the user expands its chantier
- THEN its bar goes from 4 January to 17 January
- AND the text of the bar tells that these days are planned

#### Scenario: Deleted sprint

- GIVEN a ticket without a day, and its sprint is deleted
- WHEN the page calculates its bar
- THEN the ticket has no planned days

### Requirement: Bar of a started ticket

The application SHALL show a started or almost done ticket from its known start.
The bar SHALL end on the later of its planned end and the current day.

#### Scenario: Planned end in the future

- GIVEN the current day is 8 January, and a ticket is started since 5 January
- AND its sprint ends on 17 January
- WHEN the user expands its chantier
- THEN its bar goes from 5 January to 17 January

#### Scenario: Planned end in the past

- GIVEN the current day is 20 January, and a ticket is started since 5 January
- AND its sprint ended on 17 January
- WHEN the user expands its chantier
- THEN its bar goes from 5 January to 20 January, and the ticket is late

#### Scenario: No planned end

- GIVEN a started ticket without a day and without a sprint
- WHEN the user expands its chantier
- THEN its bar ends on the current day with a soft edge
- AND the text of the bar tells that it has no planned end

#### Scenario: Date of the status in Notion

- GIVEN a synced ticket in progress, and its current status has a date before its start in todai
- WHEN the page calculates its bar
- THEN the bar starts on the date of the status

### Requirement: Bar of a complete ticket

The application SHALL end the bar of a complete ticket on its completion date.
This date SHALL be the same as in the charts.

#### Scenario: Known start

- GIVEN a ticket started on 5 January and completed on 9 January
- WHEN the user expands its chantier
- THEN its bar goes from 5 January to 9 January, and it is full

#### Scenario: Completion before the planned days

- GIVEN a ticket with the day 12 January, completed on 9 January without a start
- WHEN the user expands its chantier
- THEN its bar has only the day 9 January

#### Scenario: Completion after the planned end

- GIVEN a ticket whose sprint ended on 17 January, completed on 20 January
- WHEN the user expands its chantier
- THEN its bar ends on 20 January, and the ticket is not late

#### Scenario: No start and no planned days

- GIVEN a complete ticket without a start, a day, or a sprint
- WHEN the user expands its chantier
- THEN its bar has only the day of its completion

### Requirement: Cancelled tickets

The application SHALL NOT use the cancelled tickets on the page.

#### Scenario: Cancelled ticket

- GIVEN a chantier with a cancelled ticket
- WHEN the user expands the chantier
- THEN the page does not show this ticket
- AND the bar and the completed part of the chantier do not use it

### Requirement: Bar of a chantier

The application SHALL show a chantier from the first start to the last end of its shown tickets.

#### Scenario: Chantier with tickets

- GIVEN the bars of the tickets of a chantier go from 5 January to 30 January
- WHEN the period contains these days
- THEN the bar of the chantier goes from 5 January to 30 January
- AND the bar has the color of the chantier

#### Scenario: Completed part

- GIVEN no filter is active
- WHEN the page shows the bar of a chantier
- THEN its completed part is the same as in the list of the chantiers

#### Scenario: Open a chantier

- WHEN the user selects the bar or the name of a chantier
- THEN todai opens the page of this chantier

### Requirement: Due day of a chantier

The application SHALL show the due day of a chantier as a marker, separate from its bar.

#### Scenario: Due day after the work

- GIVEN the bar of a chantier ends on 30 January, and its due day is 10 February
- WHEN the period contains these days
- THEN the bar ends on 30 January, and the marker is on 10 February

#### Scenario: Work after the due day

- GIVEN the bar of an incomplete chantier ends five days after its due day
- WHEN the page shows this chantier
- THEN the text of the bar tells that it ends five days after its due day

#### Scenario: Due day without a bar

- GIVEN a chantier with a due day, and without a ticket with a bar
- WHEN the period contains the due day
- THEN its row has only the marker

#### Scenario: No due day

- WHEN a chantier has no due day
- THEN its row has no marker, and the page does not suggest a day

### Requirement: Tickets of a chantier

The application SHALL let the user expand a chantier to see its tickets, one on each row.

#### Scenario: Expand and collapse

- WHEN the user selects the button of the row of a chantier
- THEN its tickets appear below it, in the order of their start
- AND they disappear when the user selects the button again

#### Scenario: Many tickets

- GIVEN a chantier with 130 tickets in the period
- WHEN the user expands it
- THEN the page shows 100 tickets and the button "Show more"

#### Scenario: Open a ticket

- WHEN the user selects the bar of a ticket
- THEN todai opens the window of this ticket on the page

### Requirement: Tickets without a chantier

The application SHALL show the tickets without a chantier in the last row, "No chantier".

#### Scenario: Expand the row

- GIVEN tickets without a chantier
- WHEN the user expands "No chantier"
- THEN the page shows the bar of each of these tickets

#### Scenario: Deleted chantier

- GIVEN a ticket whose chantier is deleted
- WHEN the user opens the page
- THEN this ticket is in the row "No chantier"

#### Scenario: All the tickets have a chantier

- WHEN no ticket is without a chantier
- THEN the page does not show the row "No chantier"

### Requirement: Completed chantiers

The application SHALL hide the completed chantiers at first, and let the user show them.

#### Scenario: Show the completed chantiers

- GIVEN a completed chantier with tickets in the period
- WHEN the user turns on "Completed chantiers"
- THEN the page shows this chantier with the others

#### Scenario: Complete tickets of an incomplete chantier

- GIVEN the switch "Completed chantiers" is off
- WHEN the user expands a chantier that is not complete
- THEN the page shows its complete and incomplete tickets

### Requirement: Current day

The application SHALL show the current day as a line on all the rows.

#### Scenario: Current day in the period

- WHEN the period contains the current day
- THEN a line with the text "Today" is on this day

#### Scenario: Current day outside the period

- WHEN the period does not contain the current day
- THEN the page shows no line for it

### Requirement: Late items

The application SHALL identify a late ticket and a late chantier with an icon and a text.

#### Scenario: Late ticket

- GIVEN an incomplete ticket, and its planned end is before the current day
- WHEN the user expands its chantier
- THEN its bar has a warning icon, and its text contains "Late"

#### Scenario: Late chantier

- GIVEN an incomplete chantier, and its due day is before the current day
- WHEN the user opens the page
- THEN its row has a warning icon, and its text contains "Late"

#### Scenario: Last planned day

- WHEN the planned end of an incomplete ticket is the current day
- THEN the ticket is not late

### Requirement: Zoom

The application SHALL let the user select columns of one day, one week, or one month.

#### Scenario: First use

- WHEN the user opens the page for the first time
- THEN the page shows 26 weeks, and the current day is in the first half

#### Scenario: Change of the zoom

- WHEN the user selects "Days", "Weeks", or "Months"
- THEN the page shows 8 weeks, 26 weeks, or 12 months
- AND the day in the middle of the period stays in the period

#### Scenario: Zoom after a restart

- GIVEN the user selected "Months"
- WHEN the user starts todai again and opens the page
- THEN the page shows the months

#### Scenario: Weekends

- WHEN the user selects "Days"
- THEN a soft background shows the Saturdays and the Sundays

### Requirement: Period

The application SHALL let the user move the period.

#### Scenario: Previous and next period

- WHEN the user selects the previous or the next button
- THEN the period moves by half of its length

#### Scenario: Back to the current day

- GIVEN the period does not contain the current day
- WHEN the user selects "Today"
- THEN the period contains the current day, and its line is visible

#### Scenario: Bar larger than the period

- WHEN a bar starts before the period or ends after it
- THEN the page cuts the bar at the limit of the period
- AND the text of the bar gives its real days

#### Scenario: Item outside the period

- GIVEN no bar and no marker of three chantiers is in the period
- WHEN the page shows this period
- THEN it hides these rows, and tells that three chantiers are outside this period

### Requirement: Filter by tag

The application SHALL filter the tickets of the page with the tag that the user selects in the side panel.

#### Scenario: Selected tag

- WHEN the user selects a tag
- THEN the page uses only the tickets with this tag
- AND the bars and the completed parts of the chantiers use only these tickets
- AND the chantiers without such a ticket are hidden

#### Scenario: Sprints and due days

- GIVEN the user selected a tag
- WHEN the page shows a sprint, or a chantier with a due day
- THEN the days of the sprint and the marker of the due day do not change

#### Scenario: Tag without a ticket

- WHEN no ticket has the selected tag
- THEN the page tells it, and gives a button to remove the filter

### Requirement: Filter by person

The application SHALL filter the tickets of the page with the people that the user selects.

#### Scenario: Selected person

- WHEN the user selects a person of the team
- THEN the page uses only the tickets of this person, in the same way as for a tag

#### Scenario: Selection of another page

- GIVEN the user selected a person on the page of a sprint
- WHEN the user opens the page "Gantt"
- THEN the same person is selected

#### Scenario: Tag and person

- WHEN the user selects a tag and a person
- THEN the page uses only the tickets of this person with this tag

### Requirement: Items without dates

The application SHALL tell which chantiers have no dates, and how many tickets have none.

#### Scenario: Ticket without dates

- GIVEN a ticket that is not started, without a day and without a sprint
- WHEN the user opens the page
- THEN the ticket has no bar, and the number of tickets without dates contains it

#### Scenario: Chantier without dates

- GIVEN a chantier without a bar and without a due day
- WHEN the user selects the number of chantiers without dates
- THEN the page gives the name of this chantier, with a link to its page

### Requirement: Loading, error, and empty states

The application SHALL tell why the page shows no bar.

#### Scenario: Loading

- WHEN todai reads the data for the first time
- THEN the page shows a loading state

#### Scenario: Error

- WHEN todai cannot read the data
- THEN the page shows an error with the button "Try again"

#### Scenario: Empty workspace

- WHEN the workspace has no sprint, no chantier, and no ticket
- THEN the page tells what it shows, with links to the sprints and the chantiers

#### Scenario: No dates

- GIVEN the workspace has tickets, and no item has a date
- WHEN the user opens the page
- THEN the page tells that a ticket needs a day or a sprint to appear

#### Scenario: Empty period

- GIVEN the workspace has items with dates, and none is in the period
- WHEN the page shows this period
- THEN the page tells it, and the button "Today" stays available

### Requirement: Keyboard and screen reader

The application SHALL let the user use the page with the keyboard, and SHALL describe each bar in words.

#### Scenario: Move between the bars

- GIVEN the focus is on a bar
- WHEN the user presses an arrow, Home, or End
- THEN the focus goes to another bar, to the first bar, or to the last bar

#### Scenario: Open an item

- GIVEN the focus is on a bar
- WHEN the user presses Enter
- THEN todai opens the ticket, the sprint, or the chantier

#### Scenario: Text of a bar

- WHEN a screen reader reads the bar of a ticket
- THEN it gives the title, the days, the state, and "Late" if the ticket is late

#### Scenario: Small window

- GIVEN the window has its minimum size
- WHEN the user scrolls the timeline
- THEN the names of the rows and the titles of the columns stay visible
