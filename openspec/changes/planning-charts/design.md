# Design: charts of the sprints and the chantiers

## Decisions

The user made the first three decisions. The other decisions are part of this proposal.

| Subject               | Decision                                                                |
| --------------------- | ----------------------------------------------------------------------- |
| Position              | A third view, "Charts", on the pages of the sprints and the chantiers   |
| Completion date       | The column "Date PROD" in Notion. The user can change it                |
| Drawing               | The mockup: one sentence with the main fact, then the chart             |
| Date of each status   | One date column for each status, found by its name at first             |
| `completedAt`         | It does not change. The charts use the date from Notion before it       |
| Tickets almost done   | A second, softer curve in the progress                                  |
| History of the scope  | One line for each stay of a ticket, and not a total for each day        |
| Limit of a long stay  | 10 days, for all the statuses                                           |
| Calculations          | In TypeScript, with the weights that the progress bar uses              |
| Library               | None. The components draw the SVG, and use `d3-shape` for the curves    |

## Dates from Notion

### What was found

These facts come from the database of the user, on 26 December 2026:

- The tickets in the finished status almost always have "Date PROD", and usually with the time.
- Each ticket in a status with a date column has the date of this status.
- A ticket that goes back to a previous status can keep the dates of the later statuses.
- A finished ticket often has no date for some statuses. todai supposes that the ticket did not have these statuses.

### Reading

A synced ticket already asks Notion for all the date columns. Its snapshot gets `synced.dates`, with one date for each column.
todai keeps all these dates, and not only those of the selected columns. A change of the selection thus needs no new request.
A date column without a value has no entry. If a column has a start and an end, todai uses the start.

The table `notion_ticket_statuses` gets two columns:

| Column         | Content                                                               |
| -------------- | --------------------------------------------------------------------- |
| `date_columns` | The date columns of the database, with their ID and their name        |
| `dates`        | The column of each status, by their IDs. `NULL` for the first selection |

The old snapshots have no dates. Thus, the migration clears `fully_checked_at` in the two tables of checks.
The next synchronization then reads all the tickets. A new date column in Notion does the same.

### First selection

todai compares the name of a status and the name of a column, without "Date", capital letters, and accents.
It uses these rules, in this order:

1. The two names are the same. For example, "PROD" uses "Date PROD".
2. The name of the status ends with the name of the column, as full words. "PREPROD CHECK" can thus use "Date CHECK".

A column belongs to one status only. The first rule applies to all the statuses before the second rule.
For the second rule, more than one status can correspond to the same column. Then an almost done status gets the column.
If this does not give one status only, no status gets it, and the user can select it. An incorrect date is worse than no date.
As for the almost done statuses, `dates` stays `NULL` until the user makes a different selection.

### Completion of a ticket

todai uses the first line that applies:

| Condition                                                        | Date in the charts              |
| ---------------------------------------------------------------- | ------------------------------- |
| The ticket is cancelled or not complete                          | None                            |
| The ticket is synced, and its finished status has a date         | This date                       |
| Other complete tickets                                           | `completedAt`                   |

todai ignores a date in the future. A date without a time is the start of this day.
A time becomes a day in the time zone of the computer.

`completedAt` stays as it is for three reasons:

- The team shares it. Two teammates with different settings must not change it again and again.
- The user can complete a ticket in todai before its release. This date is then correct for the user.
- A new field in the files of the team needs a new format, which the old versions of todai refuse.

### Date of an almost done ticket

This date is for a ticket that is almost done now, or that is complete.
It is the earliest date of its almost done statuses, but never after its completion.
A complete ticket without these dates uses its completion date.
An almost done ticket without these dates uses the last edit of its page.

## History of the scope

### Why not a total for each day

A total for each day has gaps when the user does not open todai.
It also becomes incorrect when the weight of a ticket changes: the completed points can then be more than the scope.
With the stays of the tickets, the charts calculate the scope again with the current weights.

### Storage

```sql
CREATE TABLE ticket_stays (
    ticket_id TEXT NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('sprint', 'chantier')),
    group_id TEXT NOT NULL,
    -- NULL if the ticket was there before the record started.
    joined_at INTEGER,
    -- NULL while it's there.
    left_at INTEGER
);
CREATE TABLE scope_records (
    kind TEXT NOT NULL CHECK (kind IN ('sprint', 'chantier')),
    group_id TEXT NOT NULL,
    started_at INTEGER NOT NULL,
    -- Whether Notion gave all its tickets since the start of the synchronization.
    is_read INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (kind, group_id)
) WITHOUT ROWID;
```

Triggers on `tickets` write the stays, as the triggers of the search index do.
They thus record each change of a sprint, of a chantier, or of `deleted_at`.
The change can come from the user, from Notion, or from the team.
A trigger uses `updated_at` of the ticket as the time, but never a time before the start of the stay.
A restored ticket starts a new stay.

### Start of the record

| Sprint or chantier                      | Start of the record                          |
| --------------------------------------- | -------------------------------------------- |
| In the workspace before the migration   | The migration                                |
| New, and without a synchronization      | Its creation                                 |
| With a synchronization that starts later | The end of the first complete read          |

Until this start, `joined_at` stays `NULL`, because the first read adds all the tickets at the same time.
When the synchronization starts later, the end of the first read replaces the start of the record.
The tickets that this read added then get `NULL`.
In this read, a ticket that is new in todai also gets `NULL` in its other sprint or chantier.
The start of the record of that other group does not change.
If the user stops the synchronization, the next first read starts the record again.

A ticket with `joined_at` equal to `NULL` enters the scope on the day of its creation.
For a synced ticket, this is the creation of its page in Notion, and not the day of the synchronization.
The part of the scope before the start of the record is an estimate. The chart draws it as dots, and its details tell it.

If a ticket goes to the next sprint, it stays in the scope of the previous sprint until this change.
The sprint of a synced ticket changes only when todai reads Notion. The recorded time is thus that of the read.

## Calculations

The command `get_planning_chart` reads one sprint or one chantier. It changes nothing and does not ask Notion.
For each ticket that is or was there, it gives:

- its ID, its title, its Notion ID, its people, and its chantier;
- its state and its weight, as for the progress;
- its status in Notion, and the dates of its statuses;
- its completion date and its almost done date;
- its stays.

The command also gives the start of the record and the statuses, in the order of the user.
The new domain `domains/charts` uses the planning and the tickets, as Team View does.
The functions in `charts/model` make the content of the cards from the answer. They have no access to the interface.
They use `weights.ts`: a ticket without a weight counts as the median of its group.
If no ticket has a weight, the texts give numbers of tickets, and not points.

The last value of each curve is always the same as in the progress of the header. A test checks it.
A cancelled ticket is not in the scope, also for the days before its cancellation. The header has the same rule.

### Progress of a sprint

- The curve goes from the first day to the last day of the sprint. Each day has its full width.
- The tickets that were complete before the first day are in the first value.
- The even pace starts at zero and ends at the current scope on the last day.
- It goes up only from Monday to Friday. If the sprint has no such day, it goes up on all the days.
- The text compares the completed points with the pace at the current time. Less than one point is "on an even pace".
- For an ended sprint, the text gives the points that were complete at its end, and those completed later.
  The curve ends with the sprint. Its last value can thus be different from the progress of the header.

### Progress of a chantier

- A week goes from Monday to Sunday. The last value is that of the current time.
- The chart starts one week before the first completed ticket, but shows the last 26 weeks at most.
- The points before the first week that it shows are in the first value.

The probable end uses the complete weeks, with a maximum of 6:

- The fast pace is the mean of the three weeks with the most completed points.
- The slow pace is the mean of the three weeks with the fewest completed points.
- The two dates come from the points that are left, with each pace.

todai uses the first line that applies:

| Condition                                                       | Text                                               |
| --------------------------------------------------------------- | -------------------------------------------------- |
| All the tickets are complete                                    | "All the tickets are completed"                    |
| Fewer than 10 completed tickets, or fewer than 4 complete weeks | "Not enough completed tickets yet", and no chart   |
| The fast pace is zero                                           | "Nothing completed in the last 6 weeks"            |
| The slow pace is zero                                           | "Not completed before Jan 14"                      |
| The late date is more than one year away                        | "Not completed before Jan 14"                      |
| Other chantiers                                                 | "Likely completed between Jan 14 and Jan 28"       |

The probable end supposes that the scope does not change. The details of the chart tell it.
If the chantier has a due day in Notion, a vertical line shows it.
The part of the axis after today is never longer than the part before it, or than 8 weeks if this is longer.
A due day or a probable end after this limit is not in the chart. The text gives the probable end.

### Days in the current status

- Each dot is a ticket in progress or almost done, in a status with a date. The tickets to do have no dot.
- The position is the number of days since this date.
- A text gives the number of tickets in progress or almost done that have no date.
- A started ticket without a page in Notion uses `startedAt`, in the row "In progress in todai".
- The rows have the order of the statuses. A status without a ticket has no row.
- A dot after 10 days has the color `warning` and shows its number of days.
- The axis ends at 30 days, or at the oldest ticket. It never ends after 60 days: an older ticket stays at the end, with its number.
- Five dots at most can be at the same position. With more tickets, one larger dot shows their number and opens their list.

### Usual time in each status

- It uses the complete tickets that have the date of the status and a later date.
- The time in a status ends at the next date of the ticket. It includes the weekends.
- If two dates are the same day, the order of the statuses tells which one is first.
- It thus includes the time in the statuses without a date, for example a pause. The details tell it.
- The bar is the median. It shows the number of tickets that it uses.
- A status with fewer than 5 tickets has no bar, but its row tells it.
- If fewer than two statuses have a bar, the card tells it and has no chart.

### Points of each chantier

- A row has the parts of the progress bar, in the color of the chantier.
- The 8 largest chantiers have a row. One row has the others, and one row has the tickets without a chantier.
- If only one chantier is left, it has its own row.
- The name of a chantier opens its page.

## View

`ticketsView` gets the value `charts`. As the other values, it is the same for all the pages, and this computer keeps it.
The command "Show in its list" of the palette cannot show a ticket in the charts. It then uses the list for this ticket.

The people and the tags do not filter the charts. The view "Charts" thus hides them.
The header, its progress, and the messages above the tickets do not change.

The view has two columns if its width permits it. The progress and the points of each chantier always use the full width.
todai reads the data again when a ticket, a status, a sprint, or a chantier changes.

## Look

The colors come from the style guide:

| Element             | Style                                                        |
| ------------------- | ------------------------------------------------------------ |
| Completed           | The color of the chantier, or `accent` for a sprint          |
| Almost done         | The same color at 55%, as a line without a surface below it  |
| Scope               | `content`, as steps                                          |
| Even pace           | `content-muted`, with dashes                                 |
| Probable end        | The color at 18%, as a surface between the two dates         |
| Weekend, long stay  | `fill`                                                       |
| Ticket              | `content-muted`, or `warning` after 10 days                  |

Each curve has its name and its value at its end. Color is thus never the only information.
The first display is immediate. A change of the data has the duration `duration-slow`, except with reduced motion.

## Components

These components go into `shared/ui/organisms/charts/`. They do not know what a ticket is.

| Component     | Use                                                                           |
| ------------- | ----------------------------------------------------------------------------- |
| `LineChart`   | Curves on an axis of time, with a reference line, bands, and a surface        |
| `DotPlot`     | Dots on rows, on an axis of numbers. A dot is a button                        |
| `BarList`     | Horizontal bars with a name and a value. A bar can have some parts            |
| `ChartTable`  | The same numbers as a table                                                   |
| `ChartTip`    | The details of a value. `LineChart` and `DotPlot` contain it                  |

The cards use `Card`. Each card has a button that shows its numbers as a table, and the chart again.

The design of `chantier-donut` says to examine TanStack Charts for charts with axes.
todai needs only two axes, and it already has the colors, the patterns, and the lights of the design system.
The library thus adds more code than it removes. A change of this decision affects only these components.

### Keyboard

- The arrow keys move the vertical line of `LineChart` from one value to the next.
- Tab goes to one dot of `DotPlot`. The arrow keys go to the other dots, and Enter opens the ticket.
- The details show for the focus and for the pointer.

## Settings

The window "Statuses of the tickets" gets the field "Date" for each status, with the date columns and "None".
Two statuses can use the same column if the user selects it.
In the settings of the integrations, "Synced tickets" tells the column of the completion, for example "Completed on Date PROD".
If a finished status has no column, this text tells that todai uses the last edit.
If Notion does not have a selected column anymore, todai ignores it, and the settings tell it.

## Alternatives

- **Replace `completedAt`.** The teammates with different settings would change it again and again.
- **One setting for the completion only.** The three other cards need the dates of the other statuses.
- **A new page "Charts".** The user looks at a sprint or at a chantier, and the page already exists.
- **Charts above the tickets.** The header is already large, and the tickets must stay visible.
- **The date of the last edit for a status without a column.** Each edit changes it, so the days are incorrect.
- **Dates from the history of Notion.** Its API does not give the previous values of a page.

## Risks

- An automation of Notion writes the dates. If a ticket has the same status again, its date can change or not. todai cannot know it.
- The scope before the start of the record is an estimate. It does not contain the tickets that left before.
- A grouped release makes a high step in the curve. The curve of the almost done tickets shows the work before it.
