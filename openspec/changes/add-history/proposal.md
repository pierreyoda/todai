# Add a history and a complete undo

Status: proposed.

## Why

The user can lose work in todai today. Seven actions have an undo, in a message that disappears after some seconds.
For the other actions, the previous value disappears:

| Action                                         | Result today                                              |
| ---------------------------------------------- | --------------------------------------------------------- |
| Change a note or a description                 | The previous text disappears 2 seconds after the change   |
| Delete all the text of a note                  | todai deletes the note                                    |
| Delete a tag, a sprint, or a chantier          | The data stays in the database, but no screen restores it |
| Remove a link from a ticket                    | todai deletes the link                                    |
| Change a title, an estimate, tags, or an order | The previous value disappears                             |

A backup of the workspace is the only solution. It also cancels all the other changes since this backup.

The change `add-mcp-server` makes this need more important, because assistants can then change the data.

## What changes

- todai records each change of the data, with its date, its author, and the values before and after.
- Command and Z cancel the last action. Shift, Command, and Z do it again. The other systems use Control.
- A page shows the history of the workspace. The user can filter it and cancel a change, also an old one.
- A ticket and a note show their own history. The user can compare two versions of a text and restore one.
- A push to the team closes a period: the user validates all the changes since the last push.
  In a local workspace, the end of the day closes the period.

## Out of scope

- The return of the complete workspace to a past date. The backups do it.
- A shared history. The history stays on the computer, and the team files do not contain it.
- The undo of a change in Notion or GitHub.
- The undo of the actions on the backups, the workspaces, and the connections.
- The history of the display choices, for example the theme.

## Impact

- **Backend:** a new module `src-tauri/src/history/` and one migration of the workspace database. Each command that writes uses one common function.
- **Frontend:** a new page, a panel in the ticket and in the note, and two shortcuts. The seven current undo functions use the new system.
- **Dependencies:** none. There is no SQLite extension.
- **Team files:** no change of the format.
- **Privacy:** a deleted text stays in the history until its end. The user can delete the history.

## Capabilities

- `history`: the record, the undo, the periods, and the versions of the texts.
