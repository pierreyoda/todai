# Gantt mode

Status: draft. This specification is not complete. The section "To specify" of `design.md` lists the open points.

## Why

No screen shows the chantiers, their tickets, and the sprints on the same time axis.
The list of the chantiers gives a due day, and only if Notion has one. It does not show when the work starts or ends.
The charts show one sprint or one chantier at a time.
The user cannot see which chantiers overlap, or which tickets are late in the plan.

## What changes

- The side panel gets the page "Gantt", after "Chantiers". The command palette gets it too.
- The page shows the sprints on the first rows, then one row for each chantier.
- The user can expand a chantier to see one bar for each of its tickets.
- todai calculates the bars from the dates that it already has. The user enters no new date.
- The due day of a chantier is a marker, and not the end of its bar.
- A line shows the current day. The late tickets and the late chantiers have a warning icon and a text.
- The user selects a zoom: days, weeks, or months. Buttons go to the previous period, the next period, and today.
- The tags of the side panel and the people of the team filter the page.
- The page tells which chantiers and how many tickets have no dates.

## Impact

- There is no migration, and no new dependency.
- The files of the team and their format do not change.
- The page only reads the workspace. It sends no request to Notion or GitHub.
- The backend gets one command, `get_gantt`.
- The frontend gets one domain, `domains/gantt`.
- `Timeline` and `TimelineBar` of the design system get new props. No page of the application uses them today.

## Capabilities

- `gantt-view`: the page "Gantt", its bars, its filters, and its period.

## Out of scope

- A change of a date from the page, for example with a drag of a bar.
- Start days and end days that the user enters for a ticket or a chantier.
- Dependencies between tickets, and a critical path.
- The probable end of a chantier. The view "Charts" of the chantier gives it.
- The workload of each person.
- An export or a print of the page.
- The links to GitHub, and the notes.

The change `planning-charts` excluded a roadmap, because most of the chantiers have no due day.
This change does not need this day: the bar of a chantier comes from its tickets.
