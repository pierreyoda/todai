## ADDED Requirements

### Requirement: Dates of the statuses

The application SHALL read from Notion the dates of the synced tickets, and use them for the charts.

#### Scenario: First synchronization after the update

- GIVEN synced tickets from an earlier version of todai
- WHEN the next synchronization of their sprint or chantier ends
- THEN todai has their dates, also for the tickets that did not change in Notion

#### Scenario: Before this synchronization

- GIVEN todai did not read the dates yet
- WHEN the user opens the charts
- THEN they use `completedAt` for the completed tickets

#### Scenario: No connection

- GIVEN todai already read the dates
- WHEN the user opens the charts without a connection
- THEN the charts show these dates

### Requirement: Completion date in the charts

The application SHALL use the date of the finished status in Notion before the completion date of todai.

#### Scenario: Ticket in production

- GIVEN "PROD" is a finished status and uses the column "Date PROD"
- AND "Date PROD" of a ticket is 15 December, and its page has an edit on 20 December
- WHEN the user opens the charts of its sprint
- THEN the ticket is completed on 15 December

#### Scenario: No date in Notion

- GIVEN a completed ticket has no value in "Date PROD"
- THEN the charts use `completedAt`

#### Scenario: Ticket that is open again

- GIVEN a ticket went back to "In progress" and still has a "Date PROD"
- THEN the charts do not show it as completed

#### Scenario: Date in the future

- GIVEN "Date PROD" of a completed ticket is in the future
- THEN the charts use `completedAt`

#### Scenario: Other screens and the team

- WHEN todai reads the dates of a ticket
- THEN `completedAt` does not change
- AND the next push to the team has no change for this ticket

### Requirement: Selection of the date columns

The application SHALL find the date column of each status by its name.
The application SHALL let the user select a different column.

#### Scenario: First selection

- GIVEN Notion has the status "PROD" and the date column "Date PROD"
- WHEN the user did not change the selection
- THEN the status "PROD" uses the column "Date PROD"

#### Scenario: Almost the same name

- GIVEN Notion has the status "In review" and the date column "Date review"
- WHEN the user did not change the selection
- THEN the status "In review" uses the column "Date review"

#### Scenario: Column for more than one status

- GIVEN the names of two statuses end with "CHECK", and Notion has the column "Date CHECK"
- AND only one of these statuses is almost done
- WHEN the user did not change the selection
- THEN the almost done status uses this column, and the other status has no date

#### Scenario: Different selection

- WHEN the user selects a different column in the window "Statuses of the tickets", and saves
- THEN the charts use this column, without a new request to Notion

#### Scenario: No date

- WHEN the user selects "None" for a status
- THEN todai does not use a date for this status

#### Scenario: Cancel

- WHEN the user changes a column, and closes the window without saving
- THEN the selection does not change

#### Scenario: Settings of the integrations

- WHEN the user opens the settings of the integrations
- THEN the section "Synced tickets" gives the column of the completion

#### Scenario: Column that is not in Notion anymore

- GIVEN a selected column was deleted in Notion
- WHEN the user opens the settings of the integrations
- THEN a text tells it, and the charts use `completedAt`

#### Scenario: Team

- WHEN the user changes the selection
- THEN todai does not share it with the team
