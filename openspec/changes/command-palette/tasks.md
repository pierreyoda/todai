# Tasks

Before step 1, the user approves this change. Each step keeps the application usable.

## 1. Search

- [x] 1.1 Add the command `search_palette` for the tickets and the notes, with its limits. Use the query of the calendar.
- [x] 1.2 Put the completed and cancelled tickets after the others, before the limit.
- [x] 1.3 Find a ticket by its Notion ID.
- [x] 1.4 Measure the command on 5,000 tickets and 1,000 notes. The limit is 50 milliseconds.
- [x] 1.5 Test that the search of the calendar gives the same results as before.

## 2. Component

- [x] 2.1 Keep one result selected in `Combobox`, without a change for `FieldCombobox` and `FieldTokens`.
- [x] 2.2 Create `CommandPalette`: the field, the groups, the keys, the loading, the error, and the empty state.
- [x] 2.3 Add its previews, its line in the catalog, and its tests with the keyboard and the accessibility checks.
- [x] 2.4 Test it in the two themes, in a small window, and with reduced motion.

## 3. Palette in the application

- [x] 3.1 Add the shortcut and the row "Search" of the side panel. Stop the print window of the system.
- [x] 3.2 Show the pages, the chantiers, the sprints, the people, the tickets, and the notes, in the correct order.
- [x] 3.3 Open a result with Enter. Show a ticket in its window above the current page.
- [x] 3.4 Wait for the results of the typed text before Enter opens one.
- [x] 3.5 Keep the last items of each workspace, and show them before a search.

## 4. Show in a list

- [ ] 4.1 Open the correct page for a ticket, and scroll to it in a list and in a board.
- [ ] 4.2 Show more tickets, up to the selected one.
- [ ] 4.3 Tell that the filters hide the ticket, with the button "Show it".
- [ ] 4.4 Highlight a person in the two tabs of Team View.

## 5. Actions

- [ ] 5.1 Create a ticket on the current day, with the button "Open" in its message.
- [ ] 5.2 Refresh from Notion, with the synced chantier on the screen.
- [ ] 5.3 Change the workspace and the theme.
- [ ] 5.4 Show only the usable results when the workspace is not available.

## 6. Checks

- [ ] 6.1 Test the palette from each page, with the keyboard only.
- [ ] 6.2 Test a page with an unsaved change, for a different page and for a different workspace.
- [ ] 6.3 Run all the tests in the browser.
- [ ] 6.4 Update the README with the shortcut and the palette.

## 7. End

- [ ] 7.1 Let the user try the palette in the real application, with their workspace.
- [ ] 7.2 Merge the specifications into `openspec/specs/` and archive this change after the release.
