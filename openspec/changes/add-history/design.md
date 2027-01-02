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

The user made the decisions D1 (a ground and edits), D2 (no extension), and D5 (a push makes the new ground).
The user also accepted the durations of D7, the periods of a local workspace, and the export without a history.
The others are part of this proposal. The review must examine one of them first: the tables of today stay, as a copy (D1).

### D1. Each domain has a ground and edits

Each domain has two history tables. todai only adds rows to them.

- **The ground** (`<domain>_grounds`) contains the complete value of an object, after a synchronization or after many edits. The newest row of an object is its ground.
- **The edits** (`<domain>_edits`) contain each change since the ground, with the values before and after.

**Current value = the ground + the edits after it.** This is the source of truth.
A new object has no ground. Its first edit creates it, and contains its complete value.

1. A synchronization from the team or from Notion adds a ground for each object that it changes.
2. Each action of the user or of an assistant adds edits on top of the ground.
3. A push takes the ground and its edits, and adds the result as a new ground. The next edits start from it.
4. If an object has many edits after its ground, todai also adds a ground, without a push. See "Ground of volume" below.

todai never changes a ground or an edit. The old grounds are the versions of the object. Only D7 and D9 remove rows.

| Domain     | Objects in one value                    | Tables of today                          |
| ---------- | --------------------------------------- | ---------------------------------------- |
| `ticket`   | The ticket, its tags, and its links     | `tickets`, `ticket_tags`, `ticket_links` |
| `tag`      | The tag                                 | `tags`                                   |
| `sprint`   | The sprint                              | `sprints`                                |
| `chantier` | The chantier                            | `chantiers`                              |
| `note`     | The note of a day                       | `notes`                                  |
| `recap`    | The people of the recap, in their order | `recap_people`                           |

Columns of `<domain>_grounds`:

| Column         | Content                                                       |
| -------------- | ------------------------------------------------------------- |
| `id`           | UUIDv7, in the order of the time                              |
| `object_id`    | The object                                                    |
| `type`         | Why todai made the ground. See the list below                 |
| `author`       | The login of the teammate, if the value comes from a teammate |
| `period_id`    | The period of D5                                              |
| `last_edit_id` | The last edit that this value contains                        |
| `value`        | The complete object, in JSON                                  |

The column `type` is an enum:

| Type       | Why todai made the ground                                                         | Does the team have this value?            |
| ---------- | --------------------------------------------------------------------------------- | ----------------------------------------- |
| `sync_in`  | todai received the value from the team version                                    | Yes                                       |
| `sync_out` | todai sent the value to the team                                                  | Not before the `sync_in` that contains it |
| `notion`   | A refresh from Notion gave the value                                              | Not before the next `sync_in`             |
| `volume`   | The object had too many edits after its ground                                    | No                                        |
| `local`    | The period closed for data that has no team: a local workspace, or a private note | No                                        |

**Only the newest `sync_in` ground tells what the team has.** A `sync_out` comes back as a `sync_in`:

- If todai merges the changes immediately, it adds the two grounds in the same transaction.
- If the changes wait in a pull request, the first pull after the merge adds the `sync_in`, also if the value is the same.

These types agree with `sync_files`: `base_content` is the value of the last `sync_in`, and `proposed_content` is the value of an open `sync_out`.
The interface can change the names "pull" and "push" later. The types do not change.

Columns of `<domain>_edits`:

| Column             | Content                                                                    |
| ------------------ | -------------------------------------------------------------------------- |
| `id`               | UUIDv7, in the order of the time                                           |
| `entry_id`         | The action, in `history_entries`                                           |
| `object_id`        | The object                                                                 |
| `part`, `part_key` | The table and the key of the changed row, for example one link of a ticket |
| `before`, `after`  | The changed columns only, in JSON                                          |

One action can change many domains. Thus, two tables are common to all the domains:

- `history_entries`: the date, the author (`user` or `assistant`, and its name), a stable action name such as `ticket.move`, the canceled entry (`undoes_id`), and the period.
- `history_periods`: the start, the end, the reason (`sync_out` or `day`), and the address of the pull request if there is one.

**Ground of volume.** An object can have many edits before the next push. todai must then read all of them to build its value.
Thus, if an object has 500 edits after its newest ground, todai adds a ground of type `volume`, in the same transaction as the last edit.

- This ground makes only the read faster. It does not mean that the team has the changes.
- It does not close the period, and the page does not show it. The undo and the next push do not change.
- A pull never starts from a ground of volume. See D5.
- After a pull or a refresh, all the edits that are not published are again on top of the new ground. If there are 500 or more, todai adds a ground of volume immediately.

We measured the time to build one object from its ground and its edits:

| Edits after the ground | Edits of a title | Edits of a note of 5 KB |
| ---------------------- | ---------------- | ----------------------- |
| 100                    | 0.02 ms          | 0.1 ms                  |
| 1,000                  | 0.2 ms           | 1.6 ms                  |
| 10,000                 | 1.5 ms           | 17.5 ms                 |

With 500 edits as the limit, this time stays near 1 ms. The lists do not depend on it, because they read the tables of today.

**The tables of today stay, as a copy of the current value.** todai changes them in the same transaction as the edits.
The lists, the search, and the charts continue to read them. todai can build them again from the ground and the edits.

We compared the two ways to read on a temporary database with 50,000 tickets:

| Read                               | From the tables of today | From the ground and the edits |
| ---------------------------------- | ------------------------ | ----------------------------- |
| The tickets of one day             | 0.007 ms                 | 23 ms                         |
| The number of tickets for each day | 0.9 ms                   | 42 ms                         |

The full-text search and the order of the lists also need indexes on real columns.

**Data without a history:**

- `updated_at` and `updated_by`. A change of these columns only is not a change.
- The state of a link: `snapshot`, `fetched_at`, `fetch_error`, and the address that GitHub or Notion gives.
- The checks of Notion, the refused suggestions, and the notes of the team, which the user cannot change.
- `sync_files`, `sync_state`, and `sync_conflicts`. A push continues to use them to find the changes to send.
- `ticket_stays` and `scope_records`. They have a different function, and the charts continue to use them.

### D2. Triggers write the edits

todai creates temporary triggers when it opens a workspace, from the current columns of each table of D1.
They write the edits in JSON, with the functions of the usual SQLite.

All the writes use one of two functions:

```rust
state.change(Actor::User, Action::UpdateTicket, |tx| update_ticket_row(tx, params))
state.sync(GroundType::Notion, |tx| save_tickets(tx, tickets))
```

- `change` adds edits. The commands of the user and of the assistants use it.
- `sync` adds grounds. A pull and a refresh from Notion use it.

Each function does these steps:

1. It opens a transaction, and says which entry or which synchronization is open.
2. The command writes in the tables of today. The triggers record the changed rows.
3. The function keeps only the real difference for each row. For example, a save of the same tags deletes and adds the same rows. It is not a change.
4. The function commits. If there is no change, it keeps no entry.

The data and its history are in the same transaction. Thus, they always agree.

**A developer cannot forget the history.** Without one of these functions, the triggers refuse the write.
A command that does not use them fails in its first test.

**A new column is in the history automatically**, because the triggers come from the current columns.

**Migrations and restorations.** A migration writes without an entry, thus the triggers must not exist at this moment.

- When a workspace opens, todai creates the triggers after the migrations.
- `database::restore` replaces the content of an open connection, and then migrates it. todai removes the triggers before, and creates them again after.

We tested this with the SQLite of todai (3.55.0), the 19 current migrations, 50,000 tickets, and 4,000 writes in each mode:

- The triggers refuse an insertion, a change, and a deletion without an entry. They also record a deletion in cascade.
- A change of a title takes 3.25 ms without the history and 3.27 ms with it (medians, without the wait for the disk).
- After a restoration, a migration that writes fails if the triggers are still there. It operates if todai removed them.

| Alternative                             | Reason for the rejection                                  |
| --------------------------------------- | --------------------------------------------------------- |
| The session extension of SQLite         | It adds an extension to the database. The user refused it |
| Each command writes its own history     | A developer can forget a column or a command              |
| Permanent triggers in the migrations    | Each new column needs a change of the triggers            |
| Read the ground and the edits each time | It is too slow for the lists. See the measurements of D1  |

### D3. An undo is a new edit

An undo writes the previous values. It adds an entry with `undoes_id`, and its edits. To do an action again is the undo of the undo.
An undo changes only the columns that the action changed. For example:

1. The user changes the title of a ticket.
2. Later, the user completes the ticket.
3. The undo of the first action gives the previous title. The ticket stays completed.

An undo is a usual local change: it sets `updated_at` and makes `updated_by` empty. For the recap, these columns are in `recap_state`. Thus, the next push contains it.

**Conflict.** If a column changed again after the action, the undo does not write it. todai shows the two values.
The user keeps the current value or restores the old one.

| Case                                                          | Result                                                                                                           |
| ------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| The action created a ticket, a tag, a sprint, or a chantier   | The undo deletes it with `deleted_at`. Thus, a push can also delete it for the team                              |
| The action created a note or a link                           | The undo removes it                                                                                              |
| The action deleted the object                                 | The undo restores it at the same position                                                                        |
| The tag, the sprint, or the chantier of the ticket is deleted | todai keeps the reference and ignores it, as today                                                               |
| The action has many objects                                   | The undo applies to the objects without a conflict, and shows the others                                         |
| The value comes from Notion                                   | There is no undo, because the next refresh replaces the value. todai gives this reason                           |
| The action also changed Notion, as a bulk edit                | There is no undo. todai gives the link to the Notion page                                                        |
| The action stopped a synchronization with Notion              | There is no undo. It also removes checks and refused suggestions, which have no history. todai gives this reason |

The last case contains: stop the synchronization of the tickets, remove the link of a chantier to its page, and delete a sprint or a chantier with synchronized tickets.

The undo of a change of sprint or chantier adds a new stay in `ticket_stays`. The charts show that the ticket left and came back.

### D4. The shortcuts cancel the last action of the user

- Command and Z cancel the last action of the user. Shift, Command, and Z do it again. The other systems use Control.
- In a text field or an editor, these keys keep their usual function.
- They apply to the actions since the start of todai, in the active workspace.
- They never cancel an action of an assistant, of a teammate, or of Notion. The user could cancel something that is not visible.
- A message says what todai canceled, for example "Undone: move of “Call the bank”".
- Behind a window, the shortcuts do nothing.
- A change of workspace, a restoration, or a pull that changes the data empties the list of the shortcuts. The page still permits the undo.

### D5. A push makes the new ground

The edits since the last push are the open period. The user can see them together before the push.
A push publishes them. Thus, it is the validation of the period by the user.

1. The push publishes the changes: todai merges them, or proposes them in a pull request.
2. For each object with edits, todai adds a ground of type `sync_out`: the previous ground and the edits that the push contains.
3. todai closes the period, with the address of the pull request if there is one.
4. The next edit is in a new period, on top of the new ground.

A push is manual today, and the user can push many times in one day. Each push that publishes makes a ground.

| Case                                                           | Result                                                                                                                               |
| -------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| The push fails, stops at a conflict, or has nothing to publish | No new ground. The period stays open                                                                                                 |
| todai publishes a new team, with only its member               | No new ground, because this push does not contain the edits                                                                          |
| The user changes an object during the push                     | The edit stays on top of the new ground, because `last_edit_id` does not contain it                                                  |
| The pull request is still open at the next push                | The two periods show the same pull request                                                                                           |
| The user discards the changes of a closed pull request         | todai adds a `sync_in` ground with the value of the team. It replaces all the edits. The `sync_out` ground keeps the discarded value |
| A teammate changes the open pull request                       | The pull adds a `sync_out` ground with the new value and the login of the teammate                                                   |
| The workspace is local                                         | It has no push. The first change of a new day makes the `local` grounds and closes the period                                        |
| The object is a private note                                   | It never goes to the team. The push makes a `local` ground for it, because the user has only one history                             |

**Pull and refresh from Notion.** For each changed object, todai adds a ground with the received value. Its type is `sync_in` or `notion`.

- The edits that the team does not have stay on top of a `sync_in` ground. Its `last_edit_id` tells which edits the team has:
  - If the team version contains the last `sync_out`, it is the `last_edit_id` of this `sync_out`.
  - If not, for example if the pull request is still open, it is the one of the previous `sync_in`.
- A `notion` ground contains the previous ground with the values of Notion. It keeps the `last_edit_id` of this ground.
- If a pull arrives and the team does not have the last values of Notion, todai adds the `notion` ground again, on top of the `sync_in`.
- If the team and the user changed the same field, the conflict of `team-sharing` applies. The local value stays until the user selects a value.
- The page shows the pull or the refresh as one row, with the author "Team" or "Notion".
- The page does not show a `sync_in` that only confirms a `sync_out`. The period then shows "Merged".
- For a pull, the user can restore the previous value of one object. This is a new edit. The backup `pre_pull` cancels the complete pull.

**After the push, an undo is still possible.** It is then a new edit, and the next push publishes it. todai says what the team has:

- A `sync_in` contains the change: "Your team already has this change. The undo will be in your next push."
- Only a `sync_out` contains it: "This change is in your open pull request. The undo will be in your next push."

**First opening with the history.** A new workspace is empty. It has no ground and no edit. The first pull gives its first grounds.
A workspace from an older version already has data. When todai opens it the first time, it makes the history from `sync_files`:

1. If the team has the object, `base_content` becomes its first `sync_in` ground. If a pull request is open, `proposed_content` becomes its `sync_out` ground.
2. If the current value is different, one edit contains the difference. An object that the team does not have gets one edit with its complete value.
3. These edits have the action `history.start`. They have no undo, and the page does not show them.

This step is in Rust, after the migrations, because `sync_files` contains the format of the team files.

### D6. One version for each period of work

Each save adds an edit. todai puts these edits together in the same entry if all these conditions are true:

- The same author changes the same text.
- The last save is less than 5 minutes old, and the entry is less than 1 hour old.
- The period is open, and no other action changed this text between the two saves.

The entry shows the first value before and the last value after. Its undo restores the first value before.
The daily cleanup of D7 removes the edits between the first and the last, if a `sync_in` or a `local` ground contains them.

### D7. Duration and size

The texts use most of the space. A note of 5 KB with 10 versions each day uses 18 MB in one year. Each backup also contains them.

| Data                                       | Duration by default                                                      |
| ------------------------------------------ | ------------------------------------------------------------------------ |
| Edits without a long text                  | No limit                                                                 |
| Edits of the notes and the descriptions    | 90 days                                                                  |
| Grounds `sync_in`, `sync_out`, and `local` | No limit. Thus, one version of each text stays for each period           |
| Grounds `volume` and `notion`              | Until a more recent `sync_in` or `local` ground contains the same values |

- todai removes the old texts one time each day, after the automatic backup. It never removes the text of an edit that no `sync_in` or `local` ground contains, because a pull must put this edit on top of its ground.
- An action without its text stays visible, but the user cannot cancel it. The page gives the reason. The user can restore the version of the ground.
- The user can change the duration of 90 days.

**Restoration of a backup.** The history is in the database of the workspace. Thus, a restoration also replaces the history with the one of the backup.
The confirmation says this. The backup `pre_restore` contains the history from before the restoration.

### D8. Interface

**Page `/history`.** It shows the actions by day, the most recent first, 50 at a time.

- A line separates the periods, with "Not pushed" or the link to the pull request.
- Each row contains the time, the author, a sentence, and the action "Undo".
- The filters are the author, the type of object, the dates, and "Deleted", which restores the deleted objects.
- The details show the values before and after.

**History of an object.** The window of a ticket and the page of a note have a panel "History".
It shows the versions of the text. The user compares two versions, line by line, and restores one.

**Messages.** The eight current messages keep their undo, and use the common function: seven for the tickets, and one for the added chantiers.

The interface uses the component catalog of `src/lib/shared/ui/`, its keyboard rules, and its two themes.
The command palette gets the page and the action "Undo the last action".

### D9. Privacy

- The settings contain "Delete the history", with a confirmation. todai then compacts the database, thus the text disappears from the file.
- The current backups still contain the old history. The confirmation says this.
- The user can delete the history of one ticket or one note. The other objects of the same actions keep their history.
- After a deletion, todai makes the history of these objects again, as at the first opening (D5). The changes that the team does not have stay ready for the next push.
- The team files and their pull requests never contain the history.
- An export contains no history by default. An option adds it.

### D10. Relation with MCP

If `add-mcp-server` is present:

- Each change of an assistant has the author `assistant`, with its name.
- The user can cancel all the changes of an assistant during a period, with one action.
- Two new tools exist: `list_history` and `undo_change`. An assistant can cancel only its own changes.
- `delete_tag` has an undo, and becomes a standard tool.
- `delete_sprint` and `delete_chantier` also become standard tools, but only without synchronized tickets. If they have some, there is no undo (D3), and todai asks for a confirmation.

This change does not need MCP. The first one that merges defines the type `Actor`.

## Tests

- **For each command that writes:** do the action, cancel it, and compare the objects that are not deleted with the initial state. Then do it again and compare.
- **Random test:** 1000 sequences of actions that have an undo. The undo of all the actions in the inverse order gives the initial data.
- **Source of truth:** after each test, build the current values from the grounds and the edits. They must be equal to the tables of today.
- **Ground of volume:** make 1,200 edits of a ticket, then a pull, an undo, and a push. The results are the same as without the grounds of volume.
- **Types of the grounds:** a direct merge, an open pull request with a pull in between, its merge, its discard, and a refresh from Notion before a pull. After each step, the source of truth is correct.
- **First opening:** open a workspace of an older version with changes that are not published, and with an open pull request.
- **Restoration:** restore a backup of an older version on an open workspace. The migrations operate, and the triggers record the next change.
- **Synchronization:** after an action and its undo, a push contains no change. After a push and an undo, the next push contains the previous value.
- **Conflicts, groups of saves, periods, and duration:** unit tests with a controlled clock.
- **Migration:** a database with grounds and edits stays correct after a migration.
- **Speed:** the history adds less than 1 ms to a write on a database with 50,000 tickets and 100,000 entries.

## Risks

| Risk                                                     | Answer                                                                                                                                 |
| -------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| A migration renames or removes a column                  | The migration also changes the JSON of the grounds and the edits. The test of the migrations contains each type                        |
| A refresh of Notion or a pull makes many changes         | One row on the page for each refresh or pull, with a summary                                                                           |
| The database becomes too large                           | The groups of saves (D6), the duration (D7), and the visible size                                                                      |
| Many commands write today                                | The first pull request adds the functions and the grounds, without a change of the interface. The change of the commands is mechanical |
| The tables of today differ from the ground and the edits | One transaction, and the test of the source of truth. todai can build the tables again                                                 |
| The user believes that an undo also changes the team     | The message of D5                                                                                                                      |
