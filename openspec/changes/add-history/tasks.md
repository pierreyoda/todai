# Tasks

Each section is one pull request. Do the sections in order.
Sections 5 to 7 need the components of `add-design-system`. The other sections do not need them.

## 1. Common function for the writes

- [ ] 1.1 Activate the feature `session` of `rusqlite`. Check the build on macOS, Windows, and Linux.
- [ ] 1.2 Add `state.change()` with the transaction, the author, and the action. It does not record the history now.
- [ ] 1.3 Move all the commands that write to `state.change()`.
- [ ] 1.4 Make the connection of `state.db()` read only. Move the refresh of the links to a function that writes without a history.

## 2. Record of the changes

- [ ] 2.1 Add the migration with `history_entries` and `history_changes`, in the two databases.
- [ ] 2.2 Read the changes of the session and write them in JSON, without the excluded columns.
- [ ] 2.3 Put the saves of the same text together (D6).
- [ ] 2.4 Add the test of the speed.

## 3. Undo

- [ ] 3.1 Add the undo of an entry, with the conflicts and the partial results.
- [ ] 3.2 Add the test "do, cancel, compare" for each command that writes.
- [ ] 3.3 Add the random test of 1000 sequences.
- [ ] 3.4 Add the Tauri commands: list of the entries, details, undo, and versions of an object.

## 4. Undo in the interface

- [ ] 4.1 Replace the two current undo functions with the common function.
- [ ] 4.2 Add the message with the undo to the other actions that remove an object from the screen.
- [ ] 4.3 Add the shortcuts of D4, with the exceptions of the text fields and the modals.

## 5. History page

- [ ] 5.1 Add the page `/history` and its link in the side panel.
- [ ] 5.2 Add the filters, the details, the undo, and the conflicts.
- [ ] 5.3 Add the filter "Deleted" and the action "Restore".
- [ ] 5.4 Add the entry of the page to the command palette, if it exists.

## 6. Versions of the texts

- [ ] 6.1 Add the comparison of two texts, line by line.
- [ ] 6.2 Add the panel "History" to the note and to the todo.
- [ ] 6.3 Restore a version when the editor is open, without a loss of the current draft.

## 7. Duration, size, and privacy

- [ ] 7.1 Add the removal of the old versions, one time each day.
- [ ] 7.2 Add the settings: duration, size, and deletion of the history.
- [ ] 7.3 Add the deletion of the history of one object.
- [ ] 7.4 Remove the history from the exports by default. Add the option.

## 8. Backups and workspaces

- [ ] 8.1 Add the trash of the backups, for 30 days.
- [ ] 8.2 Add the undo of the removal of a workspace.
- [ ] 8.3 Add the undo of the restoration of a backup.

## 9. Final checks

- [ ] 9.1 If `add-mcp-server` exists, add the author, the two tools, and the undo of a period of an assistant (D10).
- [ ] 9.2 Use the application for one week. Measure the size of the history and compare it with D7.
- [ ] 9.3 Use the page and the shortcuts with the keyboard only, in the two themes.
- [ ] 9.4 Add the history to `README.md`, and the rule of `state.change()` to `ARCHITECTURE.md`.
- [ ] 9.5 After the release, merge the delta specification into `openspec/specs/history/`. Move this folder to `openspec/changes/archive/`.
