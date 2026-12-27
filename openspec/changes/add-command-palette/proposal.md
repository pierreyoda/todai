# Add a command palette

## Why

todai is an application for daily use. The usual actions need many steps today:

- To open a todo of another day, the user opens the calendar, searches, finds the day, and then opens the todo.
- To create a todo from a settings page, the user first goes back to the page of the day.
- To change the workspace, the user opens the menu of the side panel, or the settings.
- The application has only two global shortcuts: one for the side panel, and one for the search field of a page.

The application has pages for each function, but no common place for all the functions.
A command palette gives this place. The user opens it with one shortcut, writes some letters, and presses Enter.

The search already exists in the backend. The command `search_calendar` finds the todos and the notes of all the days.
Only the calendar uses it today.

## What changes

- Add a command palette. `Cmd+K` opens it on macOS, and `Ctrl+K` on the other systems.
- Show a visible button for the palette in the side panel.
- Find and open the pages, the todos, the notes, the tags, and the workspaces from one field.
- Create a todo from the text in the field.
- Open the calendar with a selected tag, from its address.
- Do the usual actions on a todo: open, complete, move, mark as urgent, and delete.
- Show the last actions of the user first.
- Make all these functions possible with the keyboard only, and with a screen reader.

## Out of scope

- A shortcut that works when todai is not the active application.
- Commands in natural language, for example "move all my todos to Monday".
- The compatibility with MCP. It has its own specification. See the decision D9 of `design.md`.
- Shortcuts for each action, and a page to change the shortcuts.
- Search in the content of the GitHub or Notion links.
- The actions that destroy data without an undo, for example the removal of a workspace. The palette only opens their page.

## Impact

- **Specifications:** one new capability, `command-palette`.
- **Code:** a new module `src/lib/core/actions/`, one file of actions in some domains, and the palette in `src/lib/shell/`.
- **Backend:** one new field, `completed`, in the todos that `search_calendar` returns. No migration.
- **Dependencies:** no new package. `fuse.js` is already in the project.
- **Privacy:** the palette stores only the identifiers of the last actions. It stores no text of the user.
- **Order:** the palette uses components of the change `add-design-system`. See the section "Dependencies" of `design.md`.
