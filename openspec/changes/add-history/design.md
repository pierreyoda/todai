# Design: history and undo

## Context

- Each workspace has its own SQLite database. The app database contains the list of the workspaces and of the backups.
- The backend writes in six tables of the workspace: `todos`, `tags`, `todo_tags`, `todo_links`, `notes`, and `notion_done_rules`.
- The todos and the tags have a column `deleted_at`: a deletion keeps the row. The links, the notes, and the rules really disappear.
- `Autosave` saves the complete text of a note or a description 2 seconds after the last key.
- Triggers keep the search tables (`todos_search`, `notes_search`) correct after each change.
- The restoration of a backup already makes a backup of the current state (`pre_restore`).
- `createMoveTodoMutation` and `createDeleteTodoMutation` each contain their own undo in the frontend.

## Goals

- The user never loses a text or an object because of an error, of the user or of an assistant.
- A new feature gets the history without special work. A developer cannot forget it.
- The history does not make the application slower.

## Decisions

### D1. SQLite records the changes, with the session extension

The [session extension](https://www.sqlite.org/sessionintro.html) of SQLite records the exact changes of the selected tables.
It gives the table, the key, and the columns with their values before and after.

All the writes use one function of `AppState`:

```rust
state.change(Actor::User, Action::UpdateTodo, |tx| update_todo_row(tx, params))
```

1. The function opens a transaction and a session.
2. The command writes its data.
3. The function reads the changes of the session, writes them in the history, and commits.

The data and its history are in the same transaction. They are thus always correct together.
We tested the extension on a temporary copy with the 13 current migrations. SPIKE_RESULT

| Alternative | Reason for the rejection |
| --- | --- |
| Each command writes its own history | A developer can forget a column or a complete command. |
| Triggers on each table | A trigger does not know the author or the action. Each new column needs a change of the triggers. |
| A complete copy of the database for each change | The size is too large. |
| Event sourcing: the events are the only data | It is a rewrite of the complete backend. |

**A developer cannot forget the history.** `state.db()` gives a connection that only reads (`PRAGMA query_only`).
Only `state.change()` permits a write. A command that does not use it thus fails in its first test.

### D2. Two tables

`history_entries` contains one row for each action:

| Column | Content |
| --- | --- |
| `id` | UUIDv7, thus in the order of the time |
| `created_at` | Date of the action |
| `actor_kind`, `actor_name` | `user`, `assistant`, or `system`, and the name of the assistant |
| `action` | Stable name, for example `todo.move` |
| `undoes_id` | The entry that this action cancels, if there is one |

`history_changes` contains one row for each changed object: the entry, the table, the key, the operation, and the values before and after in JSON.

- We write JSON and not the binary format of SQLite. The page can thus show the values, and a migration can change them.
- The columns that have no meaning for the user are not in the history: `updated_at`, and the state of the links (`snapshot`, `fetched_at`, `fetch_error`).
- The refresh of the links by GitHub or Notion makes no entry.
- The actions on the app database use the same tables in this database: name of a workspace, behavior of the links, automatic backups.

### D3. An undo is a new action

The history only becomes longer. An undo writes the previous values and creates a new entry with `undoes_id`.
To do an action again is the undo of the undo. The user can thus never lose a state.

An undo changes only the columns that the action changed. For example:

1. The user changes the title of a todo.
2. Later, the user marks the todo as done.
3. The undo of the first action gives the previous title. The todo stays done.

**Conflict.** If a column changed again after the action, the undo does not write it. The interface shows the two values.
The user can then keep the current value or restore the old one. The second choice is also a new action.

| Case | Result |
| --- | --- |
| The object does not exist now | The undo restores it if the action deleted it. If not, the interface explains the reason |
| A tag of the todo is deleted | The undo restores the todo without this tag, and says it |
| The action has many objects | The undo applies to all the objects without a conflict, and shows the others |

### D4. The shortcuts cancel the last action of the user

| Key | Function |
| --- | --- |
| `Cmd+Z` or `Ctrl+Z` | Cancels the last action of the user |
| `Shift+Cmd+Z` or `Ctrl+Shift+Z` | Does the canceled action again |

- In a text field or an editor, these keys keep their usual function: they change the text only.
- The shortcuts apply to the actions of the user since the start of the application, in the active workspace.
- They never cancel an action of an assistant. The user could cancel something that is not visible. The messages and the page do this.
- A message says what the application canceled, for example "Canceled: move of “Call the bank”".
- After a new action, the canceled actions cannot be done again with the shortcut. They stay in the page.
- If a modal is open, the shortcuts do nothing.

### D5. The interface

**Page `/history`.** It shows the actions by day, the most recent first, 50 at a time.

- Each row contains the time, the author, a sentence, and the action "Undo".
- The filters are the author, the type of object, and the period.
- The details of a row show the values before and after.

**History of an object.** The form of a todo and the page of a note have a panel "History".

- For a note and a description, it shows the versions. The user compares two versions, line by line, and restores one.
- For a deleted object, the page `/history` has the filter "Deleted", with the action "Restore".

**Messages.** The current messages keep their undo. They now call the common function. Each action that disappears from the screen gets a message.

The interface uses the components of `add-design-system`, its keyboard rules, and its two themes.
If `add-command-palette` is present, it gets the actions "Open the history" and "Undo the last action".

### D6. One version for each period of work

`Autosave` can save a note many times in one hour. One entry for each save is not useful.
The application thus puts the saves together in the same entry if all these conditions are true:

- The same author changes the same text.
- The last save is less than 5 minutes old.
- The entry is less than 1 hour old.
- No other action changed this text between the two saves.

The entry keeps the first value before and the last value after.

### D7. Duration and size

The texts use most of the space. An example: a note of 5 KB with 10 versions each day uses 18 MB in one year.
The automatic backups contain the history also. With 7 backups, the total becomes 144 MB.

| Data | Duration by default |
| --- | --- |
| Actions without a long text | No limit |
| Versions of the notes and of the descriptions | All for 90 days, then the last version of each day |

- The settings show the size of the history. They propose 30 days, 90 days, 1 year, or no limit for the versions.
- The application removes the old versions one time each day, after the automatic backup.
- An action whose version disappeared stays visible, but the application cannot cancel it.

### D8. Privacy

- The settings contain "Delete the history", with a confirmation. The application then compacts the database (`VACUUM`), so that the text really disappears from the file.
- The current backups still contain the old history. The confirmation says this and proposes to delete them.
- The user can delete the history of one note or one todo.
- An export contains no history by default. An option adds it.
- A backup contains the history, because its function is to restore everything.

### D9. Files and workspaces

- **Backup:** a deletion moves the file to the folder `trash` of the backups for 30 days. The page `/history` restores it. The automatic removal of the old backups does not use the trash.
- **Workspace:** a removal already keeps the database. The undo adds the workspace again with its name and its settings.
- **Restoration of a backup:** its undo restores the backup `pre_restore`. The history of the workspace is in its database, thus it also goes back.
  The entry of the restoration is in the app database and stays visible.

**Actions that stay without an undo.** The interface asks for a confirmation:

| Action | Reason |
| --- | --- |
| Disconnection of Notion | todai does not keep a deleted secret |
| Deletion of the history | This is its function |
| Export over a current file | The file is not in todai |

### D10. Relation with MCP

If `add-mcp-server` is present:

- Each change of an assistant has the author `assistant`, with its name.
- The page can cancel all the changes of an assistant during a period, with one action.
- Two new tools exist: `list_history` (read) and `undo_change` (standard). An assistant can cancel only its own changes.
- `delete_tag`, `delete_backup`, `remove_workspace`, and `restore_backup` now have an undo.
  `delete_tag` becomes a standard tool. The others stay restricted, because they use files or a complete workspace.

This change does not need MCP. The first one that merges defines the type `Actor`, and the other one uses it.

## Tests

- **For each command that writes:** do the action, cancel it, and compare all the tables with the initial state. Then do it again and compare.
- **Random test:** 1000 sequences of actions. The undo of all the actions in the inverse order gives the initial database.
- **Conflicts, groups of saves, and duration:** unit tests with a controlled clock.
- **Migration:** the history stays correct after the migration of a database with entries.
- **Speed:** a write with its history takes less than 10 ms on a database with 50,000 todos and 100,000 entries.

## Risks

| Risk | Reduction |
| --- | --- |
| A future migration renames or removes a column | Each migration must also change the JSON of the history. The test of the migrations contains entries of each type. |
| The database becomes too large | Groups of saves (D6), duration (D7), and visible size. |
| The user cancels an old action and does not understand the result | The interface shows the values before and after, and the conflicts. |
| 44 places use `state.db()` today | The first pull request adds `state.change()` only. The migration of the commands is mechanical. |
| A position of a todo is not correct after an undo | The undo restores the exact position. If two todos have the same position, their identifier gives the order, as today. |

## Open questions

The specification uses the recommended answer. The review must close these questions before the merge.

- **Q1. How long do we keep the versions of the texts?** Recommended: all for 90 days, then one version for each day.
- **Q2. Does `Cmd+Z` cancel only the actions of the user?** Recommended: yes. The changes of an assistant have their own undo in the message and in the page.
- **Q3. Does an export contain the history?** Recommended: no by default, because the user can give this file to another person.
