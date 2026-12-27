# Design: command palette

## Context

- The routes are `/`, `/today/kanban`, `/today/notes`, `/calendar`, `/calendar/notes/[day]`, and three settings pages.
- `search_calendar` searches the titles, the descriptions, and the notes with SQLite FTS5. It ignores the case and the accents.
  It accepts the start of a word. It returns a maximum of 500 todos and 200 notes, the best results first.
- `calendarSearchQueryOptions` of the domain `agenda` calls this command and keeps the results in the cache.
- `src/lib/domains/todos/model/search.ts` already uses `fuse.js` for the todos of one day.
- Each change of data is a `createXxxMutation` factory in the `api/` folder of its domain. A move and a deletion of a todo already have an undo.
- `shell` can import all the domains. A domain imports only the lower domains.

## Dependencies

The change `add-design-system` gives the visual components, the keyboard rules, and the placement rule.

- The logic (D2 to D5) does not depend on it. Its development can start first.
- The interface (D1 and D7) needs `Modal`, `Input`, `List`, `ListItem`, `Highlight`, `Kbd`, and `InlineMessage`.
  Start it when section 9 of the tasks of `add-design-system` is complete.
- This change defines the entry `CommandPalette` of the component catalog.

## Decisions

### D1. Two parts: a visual component and a container

| Part                 | Place                          | Function                                                                              |
| -------------------- | ------------------------------ | ------------------------------------------------------------------------------------- |
| `CommandPalette`     | `src/lib/shared/ui/organisms/` | Shows the field, the groups, and the rows. It knows nothing of todai                  |
| `CommandPaletteHost` | `src/lib/shell/`               | Contains the shortcut, collects the actions, searches, and starts the selected action |

The root layout `src/routes/+layout.svelte` contains the host one time. The palette thus works on all the pages.

_Alternative:_ a page `/search`. We reject it, because the user loses the current page.

### D2. Each domain describes its actions

An action is a small object. The type is in `src/lib/core/actions/`:

| Field       | Content                                                                     |
| ----------- | --------------------------------------------------------------------------- |
| `id`        | A stable name, for example `todos.create`. It never changes after a release |
| `title`     | The text that the user sees, with a verb: "Create a todo"                   |
| `keywords`  | Other words that find the action, for example "add" or "task"               |
| `group`     | `navigation`, `todos`, `notes`, `tags`, `workspaces`, or `application`      |
| `icon`      | The icon component                                                          |
| `shortcut`  | The current shortcut of the action, if it has one                           |
| `available` | False if the action cannot start now                                        |
| `run`       | The function that does the action. It returns a promise                     |

Each domain exports a factory from its `index.ts`, for example `createTodoActions`. The file is `state/actions.svelte.ts` in the domain.
The factory uses the current mutation factories. It thus keeps the same cache refresh, messages, and undo.
The host calls the factories when it starts, and puts the actions together.

`core/actions/` contains only the types and the pure rules: the search, the order, and the last actions. It contains no Svelte code.

| Alternative                                 | Reason for the rejection                                                    |
| ------------------------------------------- | --------------------------------------------------------------------------- |
| One file with all the actions in `shell`    | It would know the details of each domain, and each feature would change it. |
| A global register that each component fills | The list would depend on the visible components.                            |
| The palette sends clicks to hidden buttons  | It breaks when the interface changes.                                       |

### D3. Content of the first version

**Actions**

| Group       | Actions                                                                                        |
| ----------- | ---------------------------------------------------------------------------------------------- |
| Navigation  | Open Today, Notes, Kanban, Calendar, Workspaces, Backups, Integrations                         |
| Todos       | Create a todo with the text of the field, create a todo with the form                          |
| Notes       | Open the note of today, open the note of a date                                                |
| Tags        | Create a tag                                                                                   |
| Workspaces  | Change the workspace, make a backup of the active workspace                                    |
| Application | Show or hide the side panel, change the theme, show or hide the completed todos in the results |

"Change the theme" appears only when the theme setting of `add-design-system` exists.

**Objects**

| Object    | Source                                  | Enter                                     |
| --------- | --------------------------------------- | ----------------------------------------- |
| Todo      | `search_calendar`                       | Opens the todo in its form                |
| Note      | `search_calendar`                       | Opens the note of its day                 |
| Tag       | The list of the tags in the cache       | Opens the calendar with this tag selected |
| Workspace | The list of the workspaces in the cache | Changes the workspace                     |

**Actions on a todo:**

- Open, mark as done or not done, mark as urgent or not urgent, delete.
- Move to today, move to tomorrow, move to a date.

The text to create a todo is always the last row if the field contains a text.
If there is no other result, it is the only row, and Enter creates the todo.

### D4. Two searches, one list

- **Actions, tags, and workspaces:** `fuse.js` in the frontend, immediately. The options are those of `todos/model/search.ts`.
- **Todos and notes:** `search_calendar`, after a pause of 150 ms, as in the calendar. The palette uses the same query, thus the same cache.

The palette shows a maximum of 6 todos and 4 notes. If there are more, a row opens the calendar with the same search.
`agenda` exports `calendarSearchQueryOptions` from its `index.ts`, and a function that sets the search of the calendar.

`search_calendar` does not say if a todo is completed. We add the field `completed` to `TodoMatch`. The database does not change.

Today, each page keeps its selected tag in its own state. The palette cannot change this state.
The calendar thus reads the tag from its address: `/calendar?tag=<id>`. The settings pages already do this with `?workspace=<id>`.

A result contains only the identifier and the day of the todo. Before an action, the palette loads the todos of this day with `todosQueryOptions`.
If the todo does not exist now, the palette shows a message and refreshes the results.

**Order of the groups.** The group with the best result comes first. The todos and the notes that arrive later never move the selected row.

| Alternative                               | Reason for the rejection                                             |
| ----------------------------------------- | -------------------------------------------------------------------- |
| Load all the todos in the frontend        | The quantity of data increases each day.                             |
| A new search command in the backend       | The current command gives the necessary results, with one new field. |
| Prefixes, for example `>` for the actions | The user must learn them. We can add them later.                     |

### D5. Empty field: the last actions

If the field is empty, the palette shows the last 5 actions, then all the actions.
The identifiers are in `localStorage`, with the key `todai:recent-actions`. The code protects each read and write, as `sidePanelState` does.
The palette does not store the todos, the notes, or the searches. They can contain private data, and they belong to a workspace.
If a stored identifier does not exist now, the palette ignores it.

### D6. Completed todos are hidden by default

The usual need is to find a todo that is not completed. The palette thus hides the completed todos.
An action of the palette changes this setting: "Show completed todos in the results" or "Hide completed todos in the results".

- The value is in `localStorage`, with the key `todai:palette-show-completed`. todai has no user account, thus the setting belongs to the computer.
- The setting changes only the palette. The search of the calendar still shows all the todos.
- If the setting hides some results, a row gives their number and shows them for this search only.
- If the palette shows completed todos, they come after the others, with a visible state.

_Alternative:_ a page in the settings. We reject it for one value: the user changes it more easily where it has its effect.

### D7. Keyboard and screen reader

The palette follows the [combobox pattern](https://www.w3.org/WAI/ARIA/apg/patterns/combobox/) of the ARIA Authoring Practices Guide.
The focus stays in the field. `aria-activedescendant` gives the selected row to the screen reader.

| Key                          | Function                                                                         |
| ---------------------------- | -------------------------------------------------------------------------------- |
| `Cmd+K` or `Ctrl+K`          | Opens the palette. If it is open, closes it                                      |
| Up and down arrows           | Change the selected row. After the last row, the selection goes to the first one |
| Enter                        | Starts the selected row                                                          |
| `Cmd+Enter` or `Ctrl+Enter`  | Shows the actions of the selected todo                                           |
| Backspace in the empty field | Goes back from the actions of a todo to the results                              |
| Escape                       | Goes back to the results, then closes the palette                                |

- The first row is always selected. The user can thus press Enter immediately.
- A line at the bottom of the palette shows the keys of the selected row.
- A button on the row of a todo shows its actions. The mouse thus has the same functions.
- A live region gives the number of results after each search.
- The keys do nothing during an input method composition.
- When the palette closes, the focus goes back to the previous element. If the page changed, the focus goes to the title of the page.

`Cmd+K` is free: the Markdown editor uses only `Cmd+B` and `Cmd+I`. The palette also opens from a text field.

### D8. Safe actions

- **A modal is open:** the shortcut does nothing. The user cannot lose the content of a form.
- **A note or a description is not saved:** the palette uses the current checks.
  They are `UnsavedLeaveModal` for the navigation and `beforeWorkspaceSwitch` for the workspace.
- **An action is in progress:** its row shows it. A second Enter does nothing.
- **An action fails:** the palette stays open with the text and shows the error. The user can try again.
- **An action succeeds:** the palette closes. The current messages and undo appear.
- **No active workspace:** the palette shows only the pages of the settings and the workspaces.
- **An action without an undo:** it is not in the palette. A row opens the page that contains it.

### D9. Relation with MCP

MCP will let an external assistant use todai. Its specification comes later.
The two features need a list of actions with a stable name and a description. The identifiers of D2 can thus be the names of the MCP tools.
We do not create a common layer now. The palette runs in the frontend, and an MCP server probably calls the Rust commands directly.

### D10. Speed

- The palette appears less than 100 ms after the shortcut.
- The actions appear immediately after each key. The palette never waits for the backend to show them.
- The previous todos and notes stay visible during a new search, with a lower opacity.

## Tests

- **Unit tests** in `core/actions/`: the search with accents and typing errors, the order, the last actions, and the unknown identifiers.
- **Unit test** of the identifiers: each one is unique.
- **Architecture test:** `core/actions/` contains no Svelte code and imports only `shared`.
- **Keyboard and `axe-core` tests** on the preview page of the design system, for `CommandPalette` with example data.
- **Complete paths** with a simulated backend: open a todo of another day, create a todo, change the workspace.

## Risks

| Risk                                          | Reduction                                                                 |
| --------------------------------------------- | ------------------------------------------------------------------------- |
| The design system is late                     | Do the logic first (D2 to D5). It is tested without an interface.         |
| A new feature does not add its actions        | The checklist of the design system asks for them. The review checks them. |
| The results move while the user presses Enter | The selected row stays selected when new results arrive (D4).             |
| The search becomes slow with many todos       | FTS5 has an index. The pause of 150 ms limits the number of searches.     |

## Decisions of the user

- `Cmd+K` and `Ctrl+K` open the palette everywhere, also in the Markdown editor.
  If the editor needs a shortcut to add a link later, it must use another key.
- The palette hides the completed todos by default. The user can show them.

## Open questions

There is no open question.
