# Tasks

Before step 1, the user approves this change. Each step keeps the application usable.

## 1. Dates from Notion

- [x] 1.1 Keep all the dates of a synced ticket in its snapshot. Test the old snapshots.
- [x] 1.2 Add the migration with `date_columns` and `dates`. It also asks for a complete read of the tickets.
- [x] 1.3 Save the date columns of the database at each synchronization.
- [x] 1.4 Find the column of each status by its name. Test a column that corresponds to more than one status.
- [x] 1.5 Test that `completedAt` and the files of the team do not change.

## 2. Selection of the columns

- [x] 2.1 Add the field "Date" to the window "Statuses of the tickets", with "None".
- [x] 2.2 Give the column of the completion in the settings of the integrations. Tell when Notion does not have it anymore.
- [x] 2.3 Test the keyboard, the two themes, and a small window.

## 3. Record of the scope

- [x] 3.1 Add the migration with `ticket_stays`, `scope_records`, and the triggers.
- [x] 3.2 Set the start of the record for the existing sprints and chantiers, and for the new ones.
- [x] 3.3 Set the start again after the first complete read from Notion.
- [x] 3.4 Test each change: sprint, chantier, deletion, restoration, Notion, and team.
- [x] 3.5 Measure a synchronization of 1,000 tickets. The triggers add 10% at most.

## 4. Data and calculations

- [x] 4.1 Calculate the completion date and the almost done date of a ticket.
- [x] 4.2 Add the command `get_planning_chart`. Its limit is 50 milliseconds for 1,000 tickets.
- [x] 4.3 Write the calculations of the four cards and their texts, without the interface.
- [x] 4.4 Test that the last values are the same as in the progress of the header.
- [x] 4.5 Test the time zones, the change of the hour, the weekends, and the ended and future sprints.

## 5. Shared charts

- [x] 5.1 Create `LineChart`, with its details, its keyboard, and its reduced motion.
- [x] 5.2 Create `DotPlot` and `BarList`.
- [x] 5.3 Create `ChartTable`.
- [x] 5.4 Add their previews and their lines in the catalog. Change section 9 of the catalog.
- [x] 5.5 Test them in the two themes, in a small width, and with the accessibility checks.

## 6. View of a sprint

- [ ] 6.1 Add "Charts" to the views, without the filters. Use the list for "Show in its list" of the palette.
- [ ] 6.2 Show the progress of the sprint.
- [ ] 6.3 Show the days in the current status, and open a ticket from its dot.
- [ ] 6.4 Show the usual times and the points of each chantier.
- [ ] 6.5 Add the loading, the error, and the empty states.

## 7. View of a chantier

- [ ] 7.1 Show the progress by week, with the due day.
- [ ] 7.2 Show the probable end, and each text without a date.
- [ ] 7.3 Show the days in the current status and the usual times.

## 8. Checks

- [ ] 8.1 Compare the charts with the numbers of a copy of a real workspace. Do not keep this copy.
- [ ] 8.2 Test the two pages with the keyboard only.
- [ ] 8.3 Run all the tests in the browser.
- [ ] 8.4 Update the README with the view "Charts".

## 9. End

- [ ] 9.1 Let the user try the charts in the real application, with their workspace.
- [ ] 9.2 Merge the specifications into `openspec/specs/` and archive this change after the release.
