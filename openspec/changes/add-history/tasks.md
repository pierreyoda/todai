# Tasks

Each section is one pull request. Do the sections in order.

## 1. Common function for the writes

- [ ] 1.1 Add the migration with `history_periods`, `history_entries`, and `history_changes`.
- [ ] 1.2 Add `state.change()` with the transaction, the author, and the action.
- [ ] 1.3 Move the commands that write to `state.change()`, with the pull and the refreshes from Notion.
- [ ] 1.4 Create the temporary triggers when a workspace opens, after the migrations. They refuse a write without an entry.

## 2. Record of the changes

- [ ] 2.1 Exclude the columns of D2, with a test for each recorded table.
- [ ] 2.2 Put the saves of the same text together (D6).
- [ ] 2.3 Close the period after a push, and each day in a local workspace (D5).
- [ ] 2.4 Add the test of the speed.

## 3. Undo

- [ ] 3.1 Add the undo of an entry, with the conflicts, the partial results, and the reasons without an undo.
- [ ] 3.2 Add the test "do, cancel, compare" for each command that writes.
- [ ] 3.3 Add the random test of 1000 sequences, and the tests with a push.
- [ ] 3.4 Add the commands: list of the entries, details, undo, and versions of an object.

## 4. Undo in the interface

- [ ] 4.1 Replace the seven current undo functions with the common function.
- [ ] 4.2 Add the message with the undo to the other actions that remove an object from the screen.
- [ ] 4.3 Add the shortcuts of D4, with the exceptions of the text fields and the windows.

## 5. History page

- [ ] 5.1 Add the page `/history` and its link in the side panel.
- [ ] 5.2 Add the periods, the filters, the details, the undo, and the conflicts.
- [ ] 5.3 Add the filter "Deleted" and the action "Restore".
- [ ] 5.4 Add the page and the undo to the command palette.

## 6. Versions of the texts

- [ ] 6.1 Add the comparison of two texts, line by line.
- [ ] 6.2 Add the panel "History" to the note and to the ticket.
- [ ] 6.3 Restore a version when the editor is open, without a loss of the current draft.

## 7. Duration, size, and privacy

- [ ] 7.1 Remove the old versions, one time each day.
- [ ] 7.2 Add the settings: duration, size, and deletion of the history.
- [ ] 7.3 Add the deletion of the history of one object.
- [ ] 7.4 Remove the history from the exports by default. Add the option.

## 8. Final checks

- [ ] 8.1 If `add-mcp-server` exists, add the author, the two tools, and the undo of a period of an assistant (D10).
- [ ] 8.2 Use todai for one week. Measure the size of the history and compare it with D7.
- [ ] 8.3 Use the page and the shortcuts with the keyboard only, in the two themes.
- [ ] 8.4 Add the history to `README.md`, and the rule of `state.change()` to `ARCHITECTURE.md`.
- [ ] 8.5 After the release, merge the delta specification into `openspec/specs/history/` and archive this change.
