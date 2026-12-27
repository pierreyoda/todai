# Add a history and a complete undo

## Why

The user can lose work in todai today. Only two actions have an undo: the deletion of a todo and its move to another day.
The undo is in a message that disappears after 6 seconds.

| Action | Result today |
| --- | --- |
| Change a note or a description | The previous text disappears 2 seconds after the change |
| Delete all the text of a note | The application deletes the note |
| Delete a tag | The data stays in the database, but no screen restores the tag |
| Remove a link from a todo | The application deletes the link |
| Change a title, an estimate, tags, or an order | The previous value disappears |
| Delete a backup | The application deletes the file |

The only solution is a complete backup of the workspace. It also cancels all the other changes since this backup.

AI assistants make this need more important. The change `add-mcp-server` lets them change the data.
The user must be able to see each change, know its author, and cancel it.

## What changes

- The application records each change of the data, with its date, its author, and the values before and after.
- `Cmd+Z` cancels the last action, and `Shift+Cmd+Z` does it again. The other systems use `Ctrl`.
- A page shows the history of the workspace. The user can filter it and cancel each change, also an old one.
- A todo and a note show their own history. The user can compare two versions of a text and restore one.
- The user can restore a deleted todo, tag, link, or note at any time.
- A deleted backup goes to a trash for 30 days. The user can add a removed workspace again.
- The user controls the history: duration, size, and deletion.

## Out of scope

- The return of the complete workspace to a past date. The backups give this function.
- The history of the changes before the installation of this version.
- The history of the data of GitHub and Notion. todai only reads them.
- The synchronization between computers.
- The history of the choices of display, for example the theme.

## Impact

- **Specifications:** one new capability, `history`.
- **Backend:** a new module `src-tauri/src/history/`, one migration of the workspace database, and one of the app database.
  All the commands that write use one common function.
- **Frontend:** a new page, a panel in the todo and in the note, and two shortcuts. The current undo uses the new system.
- **Dependencies:** no new package. The feature `session` of `rusqlite` becomes active.
- **Size:** the database and its backups become larger. See the decision D7 of `design.md`.
- **Privacy:** a deleted text stays in the history until its end. The user can delete the history.
