# Tasks

This list is provisional. Before step 1, specify the points of the section "To specify" of `design.md`.
Then the team approves this change. Each step keeps the application usable.

## 1. Data

- [ ] 1.1 If the user agrees, copy a workspace. Count its tickets with a day, a sprint, a start, or no dates. Give only the totals. Do not keep the copy.
- [ ] 1.2 Share the functions of `planning_chart.rs` for the dates of the statuses and the completion. The charts do not change.
- [ ] 1.3 Add the command `get_gantt` in `commands/gantt.rs`, and register it in `lib.rs`.
- [ ] 1.4 Test the deleted, cancelled, synced, and local tickets, the tags, the people, and the known start.
- [ ] 1.5 Test that the completion dates are the same as in `get_planning_chart`.
- [ ] 1.6 Measure the command with 1,000 tickets. The limit is 50 milliseconds.

## 2. Calculations

- [ ] 2.1 Create `domains/gantt`. Add it to `DOMAINS` in `architecture.test.ts`, and to `ARCHITECTURE.md`.
- [ ] 2.2 Write the planned days and the bar of a ticket. Test each line of the tables of the design.
- [ ] 2.3 Write the bar, the late state, and the completed part of a chantier. Test a due day without a bar.
- [ ] 2.4 Write the rows of the sprints. Test sprints that overlap.
- [ ] 2.5 Write the order of the rows, the row "No chantier", and the filters.
- [ ] 2.6 Write the period, its columns, its upper titles, and the position of a day. Test February, the change of a year, and the change of the hour.
- [ ] 2.7 Write the texts of the bars and of the line at the bottom.
- [ ] 2.8 Test that the completed part is the same as in the list of the chantiers without a filter.

## 3. Design system

- [ ] 3.1 Add `groups`, `rowHeader`, `bands`, and the scroll to the current day to `Timeline`.
- [ ] 3.2 Keep the names of the rows and the titles visible during a scroll.
- [ ] 3.3 Add `icon` and `openEnd` to `TimelineBar`.
- [ ] 3.4 Update the preview, the accessibility test, and the catalog. Set the status "New".
- [ ] 3.5 Test the two themes, the reduced motion, and the contrast.

## 4. Page

- [ ] 4.1 Add the route, the link in the side panel, and the page in the palette. Use an icon of the current set.
- [ ] 4.2 Show the sprints and the chantiers, with the due days and the current day.
- [ ] 4.3 Expand a chantier to its tickets, with "Show more" after 100 tickets.
- [ ] 4.4 Add the zoom, the buttons of the period, and the storage of the zoom.
- [ ] 4.5 Open the ticket window, the page of a sprint, and the page of a chantier from the bars.
- [ ] 4.6 Connect the filter of the tags and the filter of the people.
- [ ] 4.7 Add the switch for the completed chantiers.
- [ ] 4.8 Add the line for the items outside the period and without dates.
- [ ] 4.9 Add the loading, the error, and the empty states.

## 5. Checks

- [ ] 5.1 Test the page with the keyboard only and with a screen reader.
- [ ] 5.2 Test the page at the minimum size of the window.
- [ ] 5.3 Test a workspace with 1,000 tickets and 50 chantiers.
- [ ] 5.4 Run `pnpm check`, `pnpm lint`, `pnpm test`, `pnpm test:a11y`, and the Rust tests.
- [ ] 5.5 Add the page "Gantt" to the README.

## 6. End

- [ ] 6.1 Let the user try the page in the real application, with their workspace.
- [ ] 6.2 Merge the specification into `openspec/specs/` and archive this change after the release.
