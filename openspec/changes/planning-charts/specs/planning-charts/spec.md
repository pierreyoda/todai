## ADDED Requirements

### Requirement: View "Charts"

The application SHALL show the view "Charts" on the pages of the sprints and the chantiers, after "List" and "Board".

#### Scenario: Open the charts

- GIVEN the page of a sprint
- WHEN the user selects "Charts"
- THEN the page shows the progress, the days in the current status, and the usual times
- AND it shows the points of each chantier
- AND the header with its progress does not change

#### Scenario: Chantier

- WHEN the user selects "Charts" on the page of a chantier
- THEN the page shows the progress by week, the days in the current status, and the usual times

#### Scenario: Selected view

- GIVEN the user selected "Charts" on the page of a sprint
- WHEN the user opens a chantier, or starts todai again
- THEN the page shows the charts

#### Scenario: Filters

- GIVEN the user selected a person or a tag in the list
- WHEN the user selects "Charts"
- THEN the page hides these filters, and the charts show all the tickets
- AND the filters are there again when the user goes back to the list

#### Scenario: Ticket from the palette

- GIVEN the view "Charts" is selected
- WHEN the user shows a ticket in its list from the palette
- THEN the page opens as a list, with this ticket

#### Scenario: Change of a ticket

- GIVEN the charts of a sprint on the screen
- WHEN the user completes a ticket, or Notion gives new data
- THEN the charts show the change without a new selection of the view

#### Scenario: No ticket

- WHEN the sprint or the chantier has no ticket
- THEN the view tells it, and shows no empty chart

#### Scenario: Data that todai cannot read

- WHEN todai cannot read the data of the charts
- THEN the view shows an error with the button "Try again"

### Requirement: Progress of a sprint

The application SHALL show the completed points of each day of a sprint, with its scope and an even pace.

#### Scenario: Current sprint

- GIVEN a current sprint of 214 points, with 112 completed points
- WHEN the user opens its charts
- THEN the curve of the completed points ends at 112, at the current time
- AND the scope ends at 214
- AND the text tells the difference with the even pace, and the change of the scope

#### Scenario: Same numbers as the header

- WHEN the user opens the charts of a current sprint or of a chantier
- THEN the last values are the same as in the progress of the header

#### Scenario: Weekend

- WHEN a sprint contains a weekend
- THEN the even pace does not go up on these days, and a band shows them

#### Scenario: Almost done tickets

- GIVEN a sprint has almost done tickets
- WHEN the user opens its charts
- THEN a softer curve shows the points that are completed or almost done

#### Scenario: Tickets without weights

- WHEN no ticket of the sprint has a weight
- THEN the curve and the text give the number of tickets

#### Scenario: Ended sprint

- GIVEN a sprint that ended
- WHEN the user opens its charts
- THEN the text gives the completed points at its end, and the points completed after it

#### Scenario: Future sprint

- GIVEN a sprint that did not start
- WHEN the user opens its charts
- THEN the card gives its scope and its first day, and shows no curve

#### Scenario: Details of a day

- WHEN the pointer or the keyboard goes to a day
- THEN the details give its completed points, its scope, and their change on this day

### Requirement: Progress of a chantier

The application SHALL show the completed points of each week of a chantier, with its scope and a probable end.

#### Scenario: Probable end

- GIVEN a chantier with 10 completed tickets or more, and 4 complete weeks or more
- WHEN the user opens its charts
- THEN the text gives two dates, from the fast pace and the slow pace of the last weeks
- AND the chart shows the surface between these dates

#### Scenario: Not enough completed tickets

- GIVEN a chantier with 2 completed tickets
- WHEN the user opens its charts
- THEN the card tells that there are not enough completed tickets, and gives no date

#### Scenario: Slow pace is zero

- GIVEN at least three of the last 6 weeks have no completed ticket, and another week has some
- WHEN the user opens the charts of the chantier
- THEN the text gives only the earliest date

#### Scenario: No recent work

- GIVEN no ticket was completed in the last 6 weeks
- WHEN the user opens the charts of the chantier
- THEN the text tells it, and gives no date

#### Scenario: Completed chantier

- WHEN all the tickets of a chantier are completed
- THEN the text tells it, and the chart has no probable end

#### Scenario: Due day

- GIVEN the chantier has a due day in Notion
- WHEN the user opens its charts
- THEN a vertical line shows this day

### Requirement: Days in the current status

The application SHALL show each ticket in progress as a dot, by its number of days in its current status.

#### Scenario: Ticket for a long time

- GIVEN a ticket is in the status "Review" for 14 days
- WHEN the user opens the charts
- THEN its dot is in the row "Review", in the color of a warning, with the number 14
- AND the text counts the tickets that are in their status for more than 10 days

#### Scenario: Open a ticket

- WHEN the user clicks a dot, or presses Enter on it
- THEN the window of the ticket opens above the charts

#### Scenario: Status without a date

- GIVEN three tickets in progress have no date for their status
- WHEN the user opens the charts
- THEN they have no dot, and a text tells that three tickets have no date

#### Scenario: Ticket that is not in Notion

- GIVEN a started ticket has no page in Notion
- WHEN the user opens the charts
- THEN its dot is in the row "In progress in todai", from its start in todai

#### Scenario: Other tickets

- WHEN a ticket is to do, completed, or cancelled
- THEN it has no dot

#### Scenario: Many tickets at the same position

- GIVEN eight tickets have the same status and the same number of days
- WHEN the user opens the charts
- THEN one larger dot shows the number 8, and opens the list of these tickets

### Requirement: Usual time in each status

The application SHALL show the median time of the completed tickets in each status.
The application SHALL give the number of tickets that each median uses.

#### Scenario: Median

- GIVEN 18 of 24 completed tickets have the date of "In progress" and a later date
- WHEN the user opens the charts
- THEN the row "In progress" shows the median of these 18 tickets, and the text "18 of 24"

#### Scenario: Status that a ticket did not have

- GIVEN a completed ticket has no date for "Review"
- THEN the time in "In progress" ends at its next date
- AND the median of "Review" does not use this ticket

#### Scenario: Few tickets

- GIVEN only 3 completed tickets have the date of a status
- WHEN the user opens the charts
- THEN the row of this status tells that there are not enough tickets, and has no bar

#### Scenario: Ticket that went back

- GIVEN a date of a ticket is after its completion
- THEN the median does not use this date

### Requirement: Points of each chantier

The application SHALL show the points of each chantier in a sprint, with the parts of the progress bar.

#### Scenario: Many chantiers

- GIVEN a sprint with tickets of 11 chantiers
- WHEN the user opens its charts
- THEN the 8 largest chantiers have a row each, and one row has the 3 others

#### Scenario: Tickets without a chantier

- GIVEN some tickets of the sprint have no chantier
- THEN the row "No chantier" shows their points

#### Scenario: Open a chantier

- WHEN the user clicks the name of a chantier
- THEN its page opens

### Requirement: Accessibility of the charts

The application SHALL give all the information of the charts without color, without a pointer, and without motion.

#### Scenario: Table

- WHEN the user presses the button "Show as a table" of a card
- THEN the card shows the same numbers in a table

#### Scenario: Keyboard

- GIVEN the focus in a chart
- WHEN the user presses the arrow keys
- THEN the details of the next or the previous value show

#### Scenario: Small window

- WHEN the page is narrow
- THEN the cards are in one column, and the page has no horizontal scroll bar

#### Scenario: Less motion

- WHEN the user prefers less motion
- THEN a change of the data shows immediately
