# Tasks

Each section is one pull request. Do the sections in order.
Sections 1 and 2 do not need the design system. Section 3 needs the section 9 of the tasks of `add-design-system`.

## 1. Rules of the actions

- [ ] 1.1 Create `src/lib/core/actions/` with the type `Action` and the groups.
- [ ] 1.2 Add the search of the actions with `fuse.js`: titles, keywords, accents, and typing errors.
- [ ] 1.3 Add the order of the groups and of the rows. The selected row stays selected when new results arrive.
- [ ] 1.4 Add the last 5 actions in `localStorage`, with only their identifiers.
- [ ] 1.5 Add the unit tests, and the rule of the module in `architecture.test.ts` and `ARCHITECTURE.md`.

## 2. Actions of the domains

- [ ] 2.1 Add `createTodoActions` in `todos`, for the creation and for one todo. Use the current mutation factories.
- [ ] 2.2 Add the actions of `notes`, `tags`, and `workspaces`.
- [ ] 2.3 Add the navigation and the side panel actions in `shell`.
- [ ] 2.4 Export the factories from each `index.ts`. Export `calendarSearchQueryOptions` and the function that sets the search from `agenda`.
- [ ] 2.5 Add the field `completed` to `TodoMatch` in `src-tauri/src/commands/search.rs`, with its test.
- [ ] 2.6 Read the selected tag of the calendar from `/calendar?tag=<id>`.
- [ ] 2.7 Add the test that finds an identifier used two times.

## 3. Visual component

- [ ] 3.1 Create `CommandPalette` in `src/lib/shared/ui/organisms/`, with the combobox pattern and the keys of D7.
- [ ] 3.2 Update the entry `CommandPalette` in the component catalog, with its props and its keys.
- [ ] 3.3 Show the component on the preview page: results, empty field, search in progress, error, and no result.
- [ ] 3.4 Add the keyboard tests and the `axe-core` tests, in the two themes.

## 4. Palette in the application

- [ ] 4.1 Create `CommandPaletteHost` in `src/lib/shell/`. Add it to `src/routes/+layout.svelte`.
- [ ] 4.2 Add the shortcut and the button in the side panel, also when the panel is collapsed.
- [ ] 4.3 Connect the actions, the tags, the workspaces, and the results of `search_calendar`.
- [ ] 4.4 Add the creation of a todo with the text of the field.
- [ ] 4.5 Ignore the shortcut if a modal is open. Limit the content if there is no usable workspace.
- [ ] 4.6 Add the row that opens the calendar with the same search.
- [ ] 4.7 Hide the completed todos by default. Add the setting, its action, and the row of the hidden todos.

## 5. Actions on a todo

- [ ] 5.1 Load the todo of a result before its action. Show a message if it does not exist now.
- [ ] 5.2 Open the form of the todo with Enter.
- [ ] 5.3 Show the actions of the todo with `Cmd+Enter` or `Ctrl+Enter`, and with the button of the row.
- [ ] 5.4 Add the move to a date with the date picker.

## 6. Final checks

- [ ] 6.1 Add the tests of the complete paths, with a simulated backend.
- [ ] 6.2 Measure the time between the shortcut and the palette in the real application. It is less than 100 ms.
- [ ] 6.3 Use the palette with the keyboard only and with VoiceOver, in the real application.
- [ ] 6.4 Add the palette to `README.md`.
- [ ] 6.5 After the release, merge the delta specification into `openspec/specs/command-palette/`. Move this folder to `openspec/changes/archive/`.
