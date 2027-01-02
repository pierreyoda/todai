# Tasks

Each section is one pull request. Do the sections in order.

## 1. Common functions for the writes

- [ ] 1.1 Add the migration with `history_periods`, `history_entries`, and the grounds and the edits of each domain. The type of a ground is an enum (D1).
- [ ] 1.2 Add `state.change()` and `state.sync()`, with the transaction and the real difference of each row (D2).
- [ ] 1.3 Move the commands that write to `state.change()`, and the pull and the refreshes from Notion to `state.sync()`.
- [ ] 1.4 Create the temporary triggers when a workspace opens, after the migrations. They refuse a write without an entry.
- [ ] 1.5 Remove the triggers before `database::restore`, and create them again after its migrations. Add a test with an older backup.

## 2. Grounds and edits

- [ ] 2.1 Exclude the columns of D1, with a test for each table.
- [ ] 2.2 Put the saves of the same text together (D6).
- [ ] 2.3 Add the grounds and close the period after a push, and each day in a local workspace (D5). Test each case of its table.
- [ ] 2.4 Add the grounds of a pull and of Notion, with the edits that stay on top.
- [ ] 2.5 Build the current values from the grounds and the edits. Compare them with the tables in each test.
- [ ] 2.6 Add the grounds of volume (D1). Test them with a pull, an undo, and a push.
- [ ] 2.7 Make the history of a workspace from an older version, from `sync_files` (D5).
- [ ] 2.8 Add the test of the speed.

## 3. Undo

- [ ] 3.1 Add the undo of an entry, with the conflicts, the partial results, and the reasons without an undo.
- [ ] 3.2 Add the test "do, cancel, compare" for each command that writes.
- [ ] 3.3 Add the random test of 1000 sequences, and the tests with a push.
- [ ] 3.4 Add the commands: list of the entries, details, undo, and versions of an object.

## 4. Undo in the interface

- [ ] 4.1 Replace the eight current undo functions with the common function.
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
- [ ] 7.4 Say in the confirmation of a restoration that it replaces the history.
- [ ] 7.5 Remove the history from the exports by default. Add the option.

## 8. Final checks

- [ ] 8.1 If `add-mcp-server` exists, add the author, the two tools, and the undo of a period of an assistant (D10).
- [ ] 8.2 Use todai for one week. Measure the size of the history and compare it with D7.
- [ ] 8.3 Use the page and the shortcuts with the keyboard only, in the two themes.
- [ ] 8.4 Add the history to `README.md`, and the rules of `state.change()` and `state.sync()` to `ARCHITECTURE.md`.
- [ ] 8.5 After the release, merge the delta specification into `openspec/specs/history/` and archive this change.
