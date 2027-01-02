# Design: Gantt mode

## Decisions

These decisions are provisional. The section "To specify" lists those that can change.

| Subject           | Decision                                                             |
| ----------------- | -------------------------------------------------------------------- |
| Position          | A page, "Gantt", for all the workspace                               |
| Rows              | The sprints, then the chantiers. A chantier expands to its tickets   |
| Dates of the bars | Calculated from the current data, without a new column               |
| Due day           | A marker. It does not change the bar                                 |
| Changes           | None. A bar opens the ticket, the sprint, or the chantier            |
| Data              | One new command, `get_gantt`, for all the workspace                  |
| Calculations      | In TypeScript, in `domains/gantt/model`                              |
| Drawing           | `Timeline`, `TimelineBar`, and `TimelineMarker` of the design system |
| Period            | A fixed number of columns, with buttons to move it                   |

## What the code has today

These facts come from the code of `main` at the commit `3f60c8b`.

| Item     | Dates that exist                                                                             |
| -------- | -------------------------------------------------------------------------------------------- |
| Sprint   | `start_day` and `end_day`. Both are mandatory, and the two days are in the sprint            |
| Chantier | `completed_at`. The due day is only in the snapshot of its Notion page, in `chantier_pages`  |
| Ticket   | `day` (can be `NULL`), `started_at`, and `completed_at`. It can have a sprint and a chantier |
| Status   | For a synced ticket, one date for each status with a date column                             |

- No table has a start day or an end day for a ticket or a chantier.
- No table has a dependency between tickets.
- An estimate is in minutes or in points. The maximum is 1,440 minutes or 100 points. It is not a number of days.
- If the date of a chantier in Notion has a start and an end, todai keeps only the end.
- For a synced ticket, `started_at` and `completed_at` are the last edit of its page when todai reads the new state.
- The snapshot of a page also has `due`. It can come from any date column of the page. The Gantt mode does not use it.

## Dates of a bar

### Options

| Option                                        | Advantage                             | Problem                                                                    |
| --------------------------------------------- | ------------------------------------- | -------------------------------------------------------------------------- |
| A. Calculate the bars from the current dates  | No entry, no migration, immediate use | A bar is less exact if a ticket has only a sprint                          |
| B. Add a start day and an end day to a ticket | Exact bars, which the user can move   | A second plan to maintain. It needs a migration and a new team file format |
| C. Convert the estimate to a duration         | Bars of different lengths             | A point is not a duration, and many tickets can have no estimate           |
| D. Read a start and an end from Notion        | The plan stays in Notion              | It does nothing for the tickets that are only in todai                     |

This proposal uses option A.
Option B has a high cost for a team. A file with an unknown field is incorrect, thus a new field needs a new `formatVersion`.
The old versions of todai then refuse to pull and to push.
Option A does not prevent option B or D later: the entered days can replace the calculated days.

### Planned days of a ticket

todai uses the first line that applies:

| Condition                             | Planned start           | Planned end            |
| ------------------------------------- | ----------------------- | ---------------------- |
| The ticket has a day                  | This day                | This day               |
| The ticket is in a sprint that exists | First day of the sprint | Last day of the sprint |
| Other tickets                         | None                    | None                   |

### Known start of the work

The known start is the earliest of these dates:

- `started_at`, if the ticket is started, almost done, or complete;
- the date of its current status, if the ticket is started or almost done;
- its almost done date, as the charts calculate it.

The work started at one of these dates or before. Thus, the earliest one is never too early.
The other dates of the statuses are not used. One of them can be the date of a status such as "To do".

### Bar of a ticket

| State of the ticket               | Start                              | End                                    |
| --------------------------------- | ---------------------------------- | -------------------------------------- |
| Complete                          | Known start, or else planned start | Completion date, as in the charts      |
| Started or almost done            | Known start, or else planned start | The later of the planned end and today |
| Not started, with planned days    | Planned start                      | Planned end                            |
| Not started, without planned days | No bar                             | No bar                                 |
| Cancelled                         | Not on the page                    | Not on the page                        |

- If a start is after its end, the start becomes the end. The bar then has one day.
- If a complete ticket has no start, the bar has one day: its completion.
- If a ticket is started and has no planned end, its end is open. The bar stops at today with a soft edge.
- If an almost done ticket has no known start and no planned start, the bar has one day: today.
- A date becomes a day in the time zone of the computer. The two days of a bar are in the bar.
- A ticket is late if it is not complete and its planned end is before today.

The text of a bar tells if its start is planned or known.

### Bar of a chantier

- The bar starts with the first bar of its shown tickets, and ends with the last one.
- Its due day is a separate marker. The user can thus compare the work and the due day.
- If a chantier has a due day and no bar, its row has only the marker.
- `completed_at` of the chantier is not used. For a Notion chantier, it is not always the end of the work.
- A chantier is late as in the list of the chantiers: `isLate` in `domains/planning`.
- If the bar of an incomplete chantier ends after its due day, the text gives the number of days.

The bar ends with the known plan, and it is not a forecast. The chart of the chantier gives a probable end.

### Bar of a sprint

The bar goes from the first day to the last day of the sprint.
Nothing prevents two sprints on the same days. Such sprints go on separate rows.

## Page

```text
Gantt                              [People]  < Today >   Days | Weeks | Months
                    | December            | January
                    | 7   14   21   28    | 4    11   18   25
Sprints             | [Sprint 1 ][Sprint 2 ][Sprint 3 ]
> Search            |   [=====----------|---]      <>
v Export            |        [==--------|--------------]
    First ticket    |        [==========|
    Second ticket   |                   |   [----------]
> No chantier       |     [====]        |
2 chantiers are outside this period · 1 chantier and 12 tickets have no dates
```

### Rows

- The chantiers of the user come first. Those that a synced sprint added come after them.
- In each part, the chantiers are in the order of their first day, then of their name.
- The row "No chantier" is last. It has the tickets without a chantier, or with a deleted chantier.
- "No chantier" shows no bar of its own when it is closed, because its tickets are not one work.
- The dismissed chantiers and their tickets are not on the page, as in the list of the chantiers.
- The completed chantiers are hidden first. A switch shows them.
- The tickets of a chantier are in the order of their start, then of their end, then of the workspace.
- An expanded row shows 100 tickets at first. The button "Show more" adds 100.

### Period

| Zoom   | Column    | Period    | Upper titles |
| ------ | --------- | --------- | ------------ |
| Days   | One day   | 8 weeks   | Months       |
| Weeks  | One week  | 26 weeks  | Months       |
| Months | One month | 12 months | Years        |

- The first zoom is "Weeks". todai keeps the selected zoom on this computer, as the view of the tickets.
- At first, the current day is after about a quarter of the period.
- The previous and next buttons move the period by half of its length.
- A change of the zoom keeps the day in the middle of the period.
- A week starts on Monday. A period starts at the start of a column.
- In "Months", a day has a position in its month. A bar of February is thus correct, with columns of the same width.

A row with nothing in the period is hidden. The line at the bottom gives the number of these chantiers.
The sprints row and an expanded chantier obey the same rule for their tickets.

### Colors and states

- The bar of a chantier uses the color of the chantier. Its filled part is its completed part.
- The bar of a ticket uses the color of its chantier, or the neutral tone without a chantier.
- The bar of a complete ticket is full. The other bars are empty.
- The bar of a sprint uses `accent`, and its filled part is its completed part.
- The state is always in the text of the bar. The color alone is not sufficient.
- A late item has a warning icon and the word "Late" in its text.

The completed part comes from `completedPercent` and `withWeights` of `domains/planning`.
If no filter is active, it is thus the same as in the list of the chantiers.

### Filters

- The page gives the tags to the side panel with `sidePanelTags`, as the calendar does.
- `createPeopleFilter` of `domains/people` filters the people. The selection is the same as on the other pages.
- The filters apply to the tickets. The bars and the completed parts of the chantiers then use only the shown tickets.
- The bars of the sprints do not change with the filters.
- A chantier without a shown ticket is hidden while a filter is active.

## Architecture

| Layer           | Work                                                                                   |
| --------------- | -------------------------------------------------------------------------------------- |
| Backend         | `commands/gantt.rs` with `get_gantt`                                                   |
| `shared/ui`     | New props of `Timeline` and `TimelineBar`                                              |
| `domains/gantt` | `api/` (command and query), `model/` (dates, rows, period), `state/` (zoom), and `ui/` |
| `shell`         | The link in `SidePanel.svelte`, and the page in `palette/model/pages.ts`               |
| `routes`        | `(workspace)/gantt/+page.svelte`, which connects the tags of the side panel            |

`domains/gantt` can import `people`, `planning`, `tags`, and `tickets`. No domain imports it.
`DOMAINS` in `architecture.test.ts` and the text of `ARCHITECTURE.md` get this line.

The domain `charts` is not used for this page. It is about one sprint or one chantier, and it exports only its view.

### Command

`get_gantt` gives the tickets that are not deleted and not cancelled. For each ticket, it gives:

- its ID, its title, its position, its day, its sprint, and its chantier;
- its state and its weight, as for the progress;
- its known start and its completion date, as timestamps;
- its tags;
- its assignee, its people in Notion, and if it is synced, for the filter of the people.

The sprints and the chantiers come from `sprintsQueryOptions` and `chantiersQueryOptions`.
The rules for the dates of the statuses and the completion stay in Rust, in `planning_chart.rs`.
Their functions become shared between the two commands. The charts and the Gantt mode thus never disagree.

The query key is below `planningKeys.all`. A change of a ticket or a new read of Notion thus refreshes the page.

### Alternatives for the data

- **`list_tickets` for each chantier.** It makes one call for each chantier. It also has no date of the statuses.
- **`get_planning_chart` for each chantier.** It makes the same number of calls. It also reads a history that this page does not need.
- **Dates in SQL.** The dates of the statuses are in JSON, and the local day depends on the time zone. The Rust code already does this.

## Design system

The catalog has `Timeline`, `TimelineBar`, and `TimelineMarker` with the status "Future". Their code and their preview exist.
The catalog permits this specification to change their API. The changes are:

| Component     | Change                                                                            |
| ------------- | --------------------------------------------------------------------------------- |
| `Timeline`    | `groups`: the upper titles, each with a label and a number of columns             |
| `Timeline`    | `rowHeader`: an optional snippet for the name of a row, for example with a button |
| `Timeline`    | `bands`: the columns with a soft background, for the weekends                     |
| `Timeline`    | The names of the rows and the titles stay visible during a scroll                 |
| `Timeline`    | A function to scroll to the current day                                           |
| `TimelineBar` | `icon`: before the label, for a late item                                         |
| `TimelineBar` | `openEnd`: a soft edge at the end                                                 |

`TimelineMarker` does not change. The three components get the status "New" in the catalog.
The components continue to receive numbers and labels. They do not know `Day` of `core/time`.
The catalog tells that this specification defines the change of a date with the keyboard. This change has none.

A bar has a minimum width of 24 px, for the size of a target. A short bar in "Months" is thus wider than its days.
The text of the bar gives the exact days.

### Alternatives for the drawing

- **A library for Gantt charts.** It brings its own styles, its own keyboard, and a dependency. The components already exist.
- **SVG or canvas.** The bars are buttons with a text and a focus. HTML gives these for free.

## Performance

- The limit of `get_gantt` is 50 milliseconds for 1,000 tickets, as for `get_planning_chart`.
- The page draws only the rows of the expanded chantiers. A closed chantier has one bar and a maximum of one marker.
- The period has a maximum of 56 columns. The lines of the columns are one background for each row, and not elements.
- The calculation of the bars is one pass over the tickets. A move of the period does not calculate them again.
- There is no virtual list. The limit of 100 tickets for each chantier is sufficient at first.

## Accessibility

- The arrows, Home, and End move between the bars. Enter opens the item. `Timeline` already does this.
- The text of a bar gives its name, its days, its state, and "Late" if applicable.
- The button of a row tells if the chantier is expanded.
- The page works at the minimum size of the window, 800 by 560 px. The timeline scrolls in its own area.
- If the user prefers reduced motion, the scroll to the current day is immediate.

## Risks

| Risk                                                         | Answer                                                                       |
| ------------------------------------------------------------ | ---------------------------------------------------------------------------- |
| Many tickets have only a sprint, thus many bars are the same | The chantiers are closed at first. Task 1.1 measures this before the code    |
| Many tickets have no dates                                   | The page gives their number. It does not invent a date                       |
| The start of a synced ticket is late after the first import  | The date of the status corrects it. The text tells if a start is planned     |
| The user reads the end of a bar as a promise                 | The text of the bar says "planned end", and the due day is a separate marker |

No real workspace was measured for this proposal. The part of the tickets with a day, a sprint, or a start is not known.

## To specify

No decision exists for these points. The rest of this change uses the provisional choice, and it can change.

| Point                    | Provisional choice                 | Alternatives                                                | Parts that can change                         |
| ------------------------ | ---------------------------------- | ----------------------------------------------------------- | --------------------------------------------- |
| 1. Dates of the bars     | Calculated from the current data   | Entered days, with a migration and a new team file format   | All the requirements for the bars, the impact |
| 2. Change of a date      | None, the page only reads data     | A drag of a bar, with its keyboard and its rules for Notion | Page "Gantt", keyboard, design system         |
| 3. Position              | A separate page                    | A view of the list of the chantiers                         | Page "Gantt", side panel, palette             |
| 4. Main rows             | The chantiers                      | The people of the team, or the sprints                      | Rows, filters, order                          |
| 5. Chantiers of a sprint | Visible at first                   | Hidden at first, with a switch                              | Page "Gantt", completed chantiers             |
| 6. Start day in Notion   | Not kept, todai keeps only the end | Kept in the snapshot of the page, as the start of the bar   | Bar of a chantier, reading of Notion          |

If point 2 permits a drag, these rules are also necessary:

- the items that the user can move, because Notion decides the days of some sprints and the sprint of some tickets;
- the effect of a drag on the day or on the sprint of a ticket;
- the undo, the errors, and the equivalent with the keyboard.
