# Design: history and undo

## Context

- Each workspace has its own SQLite database. Rust is the only writer.
- A ticket, a tag, a sprint, and a chantier have a column `deleted_at`: a deletion keeps the row. The links and the notes really disappear.
- A push compares each item with its base (`sync_files`). It does not use a list of changes. See `team-sharing`.
- `sync_state` and `sync_files` do not keep the previous values. Thus, they cannot give an undo.
- The triggers of `019_scope_history.sql` record when a ticket enters or leaves a sprint or a chantier. The charts use this record.
- The editors save the complete text 2 seconds after the last key.

## Goals

- The user does not lose a text or an object because of an error, of the user or of an assistant.
- A new feature gets the history without special work. A developer cannot forget it.
- The history does not make todai slower.

## Decisions

The user made the decisions D1 (no extension), D2 (only additions), and D5 (the push validates). The others are part of this proposal.

### D1. Triggers record the changes

todai creates temporary triggers when it opens a workspace, from the current columns of each recorded table.
They write the values before and after in JSON, with the functions of the usual SQLite.

All the writes use one function:

```rust
state.change(Actor::User, Action::UpdateTicket, |tx| update_ticket_row(tx, params))
```

1. The function opens a transaction, and creates the entry with its author and its action.
2. The command writes its data. The triggers add the changes to the entry.
3. The function commits. If there is no change, it removes the entry.

The data and its history are in the same transaction. Thus, they always agree.

**A developer cannot forget the history.** Without an open entry, the triggers refuse the write.
A command that does not use the function fails in its first test.

**A new column is in the history automatically**, because the triggers come from the current columns.
The migrations operate before the creation of the triggers. Thus, they make no entry.

We tested this on a temporary database with the 19 current migrations and 50,000 tickets:
the refusal operates, and the cost of the triggers is smaller than the variation of the measurement.

| Alternative                                                | Reason for the rejection                                  |
| ---------------------------------------------------------- | --------------------------------------------------------- |
| The session extension of SQLite                            | It adds an extension to the database. The user refused it |
| Each command writes its own history                        | A developer can forget a column or a command              |
| Permanent triggers in the migrations                       | Each new column needs a change of the triggers            |
| The history is the only data, and a push builds the tables | See D5                                                    |

### D2. Two tables with additions only

`history_entries` contains one row for each action:

| Column                     | Content                                                                              |
| -------------------------- | ------------------------------------------------------------------------------------ |
| `id`                       | UUIDv7, in the order of the time                                                     |
| `created_at`               | Date of the action                                                                   |
| `actor_kind`, `actor_name` | `user`, `assistant`, `team`, or `notion`, and the name of the assistant or the login |
| `action`                   | Stable name, for example `ticket.move`                                               |
| `undoes_id`                | The entry that this action cancels, if there is one                                  |
| `period_id`                | The period of D5                                                                     |

`history_changes` contains one row for each changed object: the entry, the table, the key, and the values before and after.
The table `history_periods` contains the start, the end, and the address of the pull request if there is one.

todai never changes the values of a closed period. Only the rules of D6 and D7 remove rows.

**Recorded tables:** `tickets`, `ticket_tags`, `ticket_links`, `tags`, `sprints`, `chantiers`, `notes`, and `recap_people`.

**Data without a history:**

- `updated_at` and `updated_by`. A change of these columns only is not a change.
- The state of a link: `snapshot`, `fetched_at`, `fetch_error`, and the address that GitHub or Notion gives.
- The data of the synchronization, the checks of Notion, and the notes of the team, which the user cannot change.
- `ticket_stays` and `scope_records`. They have a different function, and the charts continue to use them.

### D3. An undo is a new action

An undo writes the previous values and creates an entry with `undoes_id`. To do an action again is the undo of the undo.
An undo changes only the columns that the action changed. For example:

1. The user changes the title of a ticket.
2. Later, the user completes the ticket.
3. The undo of the first action gives the previous title. The ticket stays completed.

An undo is a usual local change: it sets `updated_at` and makes `updated_by` empty. Thus, the next push contains it.

**Conflict.** If a column changed again after the action, the undo does not write it. todai shows the two values.
The user keeps the current value or restores the old one.

| Case                                                          | Result                                                                                 |
| ------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| The action deleted the object                                 | The undo restores it at the same position                                              |
| The tag, the sprint, or the chantier of the ticket is deleted | todai keeps the reference and ignores it, as today                                     |
| The action has many objects                                   | The undo applies to the objects without a conflict, and shows the others               |
| The value comes from Notion                                   | There is no undo, because the next refresh replaces the value. todai gives this reason |
| The action also changed Notion, as a bulk edit                | There is no undo. todai gives the link to the Notion page                              |

The undo of a change of sprint or chantier adds a new stay in `ticket_stays`. The charts show that the ticket left and came back.

### D4. The shortcuts cancel the last action of the user

- Command and Z cancel the last action of the user. Shift, Command, and Z do it again. The other systems use Control.
- In a text field or an editor, these keys keep their usual function.
- They apply to the actions since the start of todai, in the active workspace.
- They never cancel an action of an assistant, of a teammate, or of Notion. The user could cancel something that is not visible.
- A message says what todai canceled, for example "Undone: move of “Call the bank”".
- Behind a window, the shortcuts do nothing.
- A change of workspace or a pull empties the list of the shortcuts. The page still permits the undo.

### D5. A push closes the period

The changes since the last push are the open period. The user can see them together before the push.
A push publishes them. Thus, it is the validation of the period by the user.

1. The push succeeds, and its pull request contains the changes.
2. todai closes the period, with the address of the pull request.
3. The next change opens a new period.

- If a push fails or stops at a conflict, the period stays open.
- If the user discards the changes of a closed pull request, the entry of this action has the previous values.
- In a local workspace, the first change of a new day closes the previous period.
- The private notes never go to the team. A push also closes their period, because the user has only one history.

**The tables change immediately, and not at the push.** todai does not build the tables from the history. The reasons are:

- The lists, the search, and the charts read the tables. They must show a change immediately.
- A push is manual, and a local workspace has none. The changes could wait for weeks.
- A push already compares the tables with its base. A second source of changes could be different from the first.

**After the period closes, an undo is still possible.** It is then a new change, and the next push publishes it.
todai says it: "Your team already has this change. The undo will be in your next push."

**Pull.** The changes of a pull are one entry with the author `team`. For each object, the details give the login of the teammate.
The user can cancel the change of one object. The backup `pre_pull` cancels the complete pull.

### D6. One version for each period of work

todai puts the saves of a text together in the same entry if all these conditions are true:

- The same author changes the same text.
- The last save is less than 5 minutes old, and the entry is less than 1 hour old.
- The period is open, and no other action changed this text between the two saves.

The entry keeps the first value before and the last value after.

### D7. Duration and size

The texts use most of the space. A note of 5 KB with 10 versions each day uses 18 MB in one year. Each backup also contains them.

| Data                                       | Duration by default                                          |
| ------------------------------------------ | ------------------------------------------------------------ |
| Actions without a long text                | No limit                                                     |
| Versions of the notes and the descriptions | All for 90 days, then the last version of each closed period |

- todai removes the old versions one time each day, after the automatic backup.
- An action without its version stays visible, but the user cannot cancel it. The page gives the reason.

### D8. Interface

**Page `/history`.** It shows the actions by day, the most recent first, 50 at a time.

- A line separates the periods, with "Not pushed" or the link to the pull request.
- Each row contains the time, the author, a sentence, and the action "Undo".
- The filters are the author, the type of object, the dates, and "Deleted", which restores the deleted objects.
- The details show the values before and after.

**History of an object.** The window of a ticket and the page of a note have a panel "History".
It shows the versions of the text. The user compares two versions, line by line, and restores one.

**Messages.** The seven current messages keep their undo, and use the common function.

The interface uses the component catalog of `src/lib/shared/ui/`, its keyboard rules, and its two themes.
The command palette gets the page and the action "Undo the last action".

### D9. Privacy

- The settings contain "Delete the history", with a confirmation. todai then compacts the database, thus the text disappears from the file.
- The current backups still contain the old history. The confirmation says this.
- The user can delete the history of one ticket or one note.
- The team files and their pull requests never contain the history.
- An export contains no history by default. An option adds it.

### D10. Relation with MCP

If `add-mcp-server` is present:

- Each change of an assistant has the author `assistant`, with its name.
- The user can cancel all the changes of an assistant during a period, with one action.
- Two new tools exist: `list_history` and `undo_change`. An assistant can cancel only its own changes.
- `delete_tag`, `delete_sprint`, and `delete_chantier` have an undo, and become standard tools.

This change does not need MCP. The first one that merges defines the type `Actor`.

## Tests

- **For each command that writes:** do the action, cancel it, and compare the recorded tables with the initial state. Then do it again and compare.
- **Random test:** 1000 sequences of actions. The undo of all the actions in the inverse order gives the initial data.
- **Synchronization:** after an action and its undo, a push contains no change. After a push and an undo, the next push contains the previous value.
- **Conflicts, groups of saves, periods, and duration:** unit tests with a controlled clock.
- **Migration:** a database with entries stays correct after a migration.
- **Speed:** the history adds less than 1 ms to a write on a database with 50,000 tickets and 100,000 entries.

## Risks

| Risk                                                 | Answer                                                                                                       |
| ---------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| A migration renames or removes a column              | The migration also changes the JSON of the history. The test of the migrations contains entries of each type |
| A refresh of Notion or a pull makes many changes     | One entry for each refresh or pull. The page shows a summary                                                 |
| The database becomes too large                       | The groups of saves (D6), the duration (D7), and the visible size                                            |
| Many commands write today                            | The first pull request adds only the function. The change of the commands is mechanical                      |
| The user believes that an undo also changes the team | The message of D5                                                                                            |

## Open questions

The specification uses the recommended answer. The review must close these questions before the merge.

- **Q1. How long do we keep the versions of the texts?** Recommended: all for 90 days, then one version for each period.
- **Q2. In a local workspace, does the day close the period?** Recommended: yes, because this workspace has no push.
- **Q3. Does an export contain the history?** Recommended: no by default, because the user can give this file to another person.
