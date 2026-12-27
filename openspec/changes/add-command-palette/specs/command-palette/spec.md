# Command palette

## ADDED Requirements

### Requirement: Open and close the palette

The application SHALL open the command palette with `Cmd+K` on macOS and `Ctrl+K` on the other systems, on each page.
The side panel SHALL contain a button that opens the palette and shows this shortcut.

#### Scenario: Open with the keyboard

- WHEN the user presses the shortcut on a page
- THEN the palette opens above the page
- AND the focus is in the search field

#### Scenario: Open from a text field

- WHEN the focus is in a text field and the user presses the shortcut
- THEN the palette opens
- AND the text of the field does not change

#### Scenario: Open from the Markdown editor

- WHEN the user writes a note and presses the shortcut
- THEN the palette opens
- AND after it closes, the cursor is at the same place in the note

#### Scenario: Open with the mouse

- WHEN the user clicks the button in the side panel
- THEN the palette opens

#### Scenario: Close

- WHEN the user presses Escape, presses the shortcut again, or clicks outside the palette
- THEN the palette closes
- AND the focus goes back to the previous element

#### Scenario: Modal already open

- WHEN a modal is open and the user presses the shortcut
- THEN the palette does not open
- AND the modal keeps its content

### Requirement: Find actions and objects

The palette SHALL find the actions, the todos, the notes, the tags, and the workspaces from one field.
The search SHALL ignore the case and the accents.

#### Scenario: Find an action

- WHEN the user writes "kan"
- THEN the results contain the action that opens the Kanban page

#### Scenario: Find an action with another word

- WHEN the user writes "add"
- THEN the results contain the action that creates a todo

#### Scenario: Find a todo of another day

- WHEN the user writes the start of a word from the title of a todo of last month
- THEN the results contain this todo with its day
- AND the palette highlights the word

#### Scenario: Accents

- WHEN the user writes "reunion"
- THEN the results contain the todo "Réunion d'équipe"

#### Scenario: Many results

- WHEN more todos or notes match than the palette can show
- THEN the palette shows the best results
- AND a row opens the calendar with the same search

#### Scenario: Results that arrive late

- WHEN the todos and the notes arrive after the actions
- THEN the selected row stays selected

#### Scenario: Search error

- WHEN the search of the todos and the notes fails
- THEN the palette shows an error message
- AND the actions stay available

### Requirement: Completed todos in the results

The palette SHALL hide the completed todos by default.
The palette SHALL let the user show or hide them, and SHALL keep this selection after a restart.

#### Scenario: Default

- WHEN the user has not changed the setting and a completed todo matches the text
- THEN the results do not contain this todo
- AND a row gives the number of the hidden todos

#### Scenario: Show them one time

- WHEN the user selects the row of the hidden todos
- THEN the palette shows the completed todos for this search
- AND the setting does not change

#### Scenario: Show them always

- WHEN the user starts the action "Show completed todos in the results"
- THEN the next searches contain the completed todos, after the other todos and with their state
- AND the setting stays the same after a restart

#### Scenario: Calendar

- WHEN the palette hides the completed todos and the user searches in the calendar
- THEN the calendar shows the completed todos as before

### Requirement: Create a todo

The palette SHALL let the user create a todo for today with the text of the field.

#### Scenario: Create from the text

- WHEN the user writes "Call the bank", selects the creation row, and presses Enter
- THEN the application creates the todo "Call the bank" for today
- AND the palette closes

#### Scenario: No other result

- WHEN no action and no object matches the text
- THEN the creation row is the selected row

#### Scenario: Creation error

- WHEN the application cannot create the todo
- THEN the palette stays open and keeps the text
- AND it shows the error

### Requirement: Open a result

The palette SHALL open the selected page or object when the user presses Enter or clicks the row.

#### Scenario: Open a page

- WHEN the user selects "Calendar" and presses Enter
- THEN the application shows the calendar
- AND the focus goes to the title of the page

#### Scenario: Open a todo

- WHEN the user selects a todo and presses Enter
- THEN the application opens the form of this todo

#### Scenario: Open a note

- WHEN the user selects a note and presses Enter
- THEN the application opens the note of its day

#### Scenario: Open a tag

- WHEN the user selects a tag and presses Enter
- THEN the application opens the calendar with this tag selected

#### Scenario: Object that does not exist now

- WHEN the user selects a todo that another action deleted
- THEN the palette shows a message and refreshes the results

### Requirement: Actions on a todo

The palette SHALL let the user open, complete, move, mark as urgent, and delete a todo from its result.

#### Scenario: Show the actions

- WHEN the user selects a todo and presses `Cmd+Enter` or `Ctrl+Enter`
- THEN the palette shows the actions of this todo
- AND the title of the todo stays visible

#### Scenario: Show the actions with the mouse

- WHEN the user clicks the actions button of a todo
- THEN the palette shows the actions of this todo

#### Scenario: Go back to the results

- WHEN the palette shows the actions of a todo and the user presses Escape
- THEN the palette shows the previous results and the previous text

#### Scenario: Move a todo

- WHEN the user selects "Move to tomorrow"
- THEN the application moves the todo to the next day
- AND it shows the message with the undo action

#### Scenario: Delete a todo

- WHEN the user selects "Delete"
- THEN the application deletes the todo
- AND it shows the message with the undo action

### Requirement: Change the workspace

The palette SHALL let the user change the active workspace.

#### Scenario: Change

- WHEN the user selects another workspace and presses Enter
- THEN the application changes the active workspace
- AND the palette closes

#### Scenario: Note that is not saved

- WHEN a note is not saved and the user selects another workspace
- THEN the application does the same checks as for a change from the side panel

#### Scenario: No active workspace

- WHEN the application has no usable workspace
- THEN the palette shows only the settings pages and the workspaces

### Requirement: Last actions

The palette SHALL show the last 5 actions of the user first if the field is empty.
The application SHALL store only the identifiers of these actions.

#### Scenario: Open after an action

- WHEN the user opened the Kanban page with the palette and opens the palette again
- THEN the action that opens the Kanban page is the first row

#### Scenario: Private data

- WHEN the user searches for a text or opens a todo
- THEN the application stores neither the text nor the todo in the last actions

#### Scenario: Action that does not exist now

- WHEN a stored identifier matches no action
- THEN the palette ignores it

### Requirement: Keyboard and screen reader

The palette SHALL be usable with the keyboard only and with a screen reader.

#### Scenario: Change the selected row

- WHEN the user presses the down arrow or the up arrow
- THEN the selected row changes and stays visible
- AND the focus stays in the field

#### Scenario: Screen reader

- WHEN the selected row changes
- THEN the screen reader reads its title and its group

#### Scenario: Number of results

- WHEN a search is complete
- THEN the screen reader reads the number of results

#### Scenario: Input method composition

- WHEN the user composes a character with an input method and presses Enter
- THEN the palette starts no action

### Requirement: Safe actions

The palette SHALL start an action one time for each request.
The palette SHALL not contain an action that destroys data without an undo.

#### Scenario: Action in progress

- WHEN an action is in progress and the user presses Enter again
- THEN the palette does not start a second action

#### Scenario: Removal of a workspace

- WHEN the user writes "remove workspace"
- THEN the palette shows a row that opens the page of the workspaces
- AND the palette removes no workspace

### Requirement: Immediate response

The palette SHALL appear less than 100 ms after the shortcut.
The palette SHALL show the matching actions without a wait for the search of the todos and the notes.

#### Scenario: Slow search

- WHEN the search of the todos and the notes takes one second
- THEN the matching actions are visible and usable during this time
