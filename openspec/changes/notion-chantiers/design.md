# Design: chantiers from Notion

## Decisions

The user made the first four decisions. The other decisions are part of this proposal.

| Subject          | Decision                                                                                |
| ---------------- | --------------------------------------------------------------------------------------- |
| Direction        | Read only. todai never writes to Notion                                                 |
| Import           | The user selects the chantiers. todai suggests new ones                                 |
| Tickets          | todai offers to add the matching tickets. It never adds them without the user           |
| Text of the page | A button opens the page in Notion. The notes belong to todai                            |
| Database         | At most one for each workspace                                                          |
| Shared data      | The link, the name, the color, the notes, the completion, and the setup of the database |
| Local data       | The status, the type, the lead, the due date, the number of tickets, and the filters    |
| Format version   | It stays 1, because this change is part of the first release of team sharing            |

A linked chantier is a chantier with a Notion page. An unlinked chantier has no Notion page.

## Origin of each value

| Value                       | Linked chantier                                         | Unlinked chantier |
| --------------------------- | ------------------------------------------------------- | ----------------- |
| Name                        | Notion. The user cannot change it in todai              | todai             |
| Completion                  | Notion, from the finished statuses                      | todai             |
| Status, type, lead, due day | Notion                                                  | None              |
| Number of Notion tickets    | Notion                                                  | None              |
| Color                       | todai. The first value comes from the color of the type | todai             |
| Notes                       | todai. They are the current `description` field         | todai             |
| Tickets and their progress  | todai                                                   | todai             |

## Setup of the database

The user selects these columns. todai suggests a column when its kind and its name match.

| Column            | Kind in Notion                        | Necessary |
| ----------------- | ------------------------------------- | --------- |
| Status            | Status or select                      | Yes       |
| Type              | Select or multi-select                | No        |
| Lead              | People                                | No        |
| Due day           | Date                                  | No        |
| Number of tickets | Rollup or formula that gives a number | No        |

- The user selects at least one finished status.
- For a Status column, todai suggests the options of the Complete group. A select column has no groups.
- If the workspace already has a "Done when" rule for this database, todai suggests the values of this rule.
- todai then uses the finished statuses also for the ticket links to pages of this database. Thus, there is only one rule.
- todai keeps the ID of each column and of each option. A new name in Notion does not break the setup.
- If the user selects a different database, the chantiers of the previous database become unlinked.
- A date with a start and an end gives its end as the due day.
- If a multi-select has more than one type, todai uses the first one for the color.

todai lists the databases with the search of Notion, and the user can type a part of the title.
The list has the 100 databases that changed last. This search can miss a database.
Thus, the user can also paste the address of the database, or the address of one of its pages.
For the ID of a page, `GET /databases/{id}` answers 400. todai then reads the page to find its database.

## Team files

### `notion.json`

```json
{
  "database": {
    "dataSourceId": "0b7c1f7a-2f0e-4a57-9d6c-3f1f0c5a9e11",
    "title": "Chantiers",
    "statusColumn": { "id": "aB%3Fz", "name": "Status" },
    "typeColumn": { "id": "k%40Qp", "name": "Type" },
    "leadColumn": { "id": "Zx1w", "name": "Lead" },
    "dueColumn": { "id": "mN%7Cs", "name": "Due" },
    "ticketCountColumn": null,
    "finishedOptions": [
      { "id": "f0c1", "name": "Delivered" },
      { "id": "a93e", "name": "Abandoned" }
    ]
  },
  "createdAt": "2026-12-22T10:00:00Z",
  "updatedAt": "2026-12-22T10:00:00Z",
  "updatedBy": "octocat"
}
```

- The file does not exist until a member selects a database.
- `database` is `null` after a member stops the use of the database.
- `database` is one field for the merge. The columns of two databases thus never mix.
- `finishedOptions` is in the order of the IDs.

### `chantiers/<id>.json`

The file gets one field after `description`. It is `null` for an unlinked chantier.

```json
{
  "notionPageId": "0b7c1f7a2f0e4a579d6c3f1f0c5a9e22"
}
```

- The ID has 32 hexadecimal digits in lowercase, as in the links of tickets.
- The address of the page comes from this ID. The file does not contain the address.
- A deleted chantier keeps its `notionPageId`.

### ID of an imported chantier

Two members can import the same page before they synchronize. The two chantiers must then have the same ID.

- The ID is a UUIDv7 that todai calculates from the page.
- Its time is the creation time of the page. Its other bytes are the last 10 bytes of the page ID.
- An unlinked chantier keeps its own ID when the user links it.
- If the workspace has a deleted chantier for the page, an import restores this chantier. Its tickets then return to it.
- If it has more than one, the import restores the oldest one.
- If a chantier that is not deleted already has the calculated ID, the import uses a new ID. This occurs after an unlink.

### Merge

| Case                                             | Result                                   |
| ------------------------------------------------ | ---------------------------------------- |
| Both sides changed the name of a linked chantier | Keep the most recent change              |
| Both sides changed `completedAt`                 | Keep the most recent change, as before   |
| Both sides changed `notionPageId`                | Ask the user if the values are different |
| Both sides changed the database                  | Ask one question for the whole database  |
| Both sides imported the same page                | One chantier. The other fields merge     |

The rule for the name needs the item, because it applies only if both sides have the same `notionPageId`.

### Duplicates

Two chantiers can have the same page if one member links a chantier and a different member imports the page.
After a pull, todai keeps only one of them, in the same transaction.

1. todai keeps the chantier with the oldest `createdAt`. If the times are equal, it keeps the one with the smaller ID.
2. It moves the tickets of the other chantier to the chantier that it keeps.
3. If the two notes are different, it adds the other notes after the notes that it keeps.
4. It deletes the other chantier.

- Each computer gets the same result. Thus, there is no conflict.
- A teammate can later push a ticket with the deleted duplicate. The next pull moves this ticket too.
- If a conflict asks for the page of a chantier, todai compares this chantier only after the answer.
- On one computer, todai refuses the link to a page that a different chantier has. Thus, only a pull can make duplicates.

## Local storage

The migration `2026-12-22-02-notion_chantiers/up.sql` contains these changes. The two older migrations do not change.
The migration `2026-12-22-03-notion_checks/up.sql` then adds the values of the checks: the last statuses and column names, and the
database of each page. The migration `2026-12-22-04-matching_tickets/up.sql` adds a view of the tickets to offer.

| Table                   | Contents                                                                     |
| ----------------------- | ---------------------------------------------------------------------------- |
| `chantiers`             | New column `notion_page_id`                                                  |
| `notion_database`       | At most one row: the content of `notion.json`                                |
| `notion_database_state` | The times of the last checks, the filters, and the choice about suggestions  |
| `chantier_pages`        | For each linked page: the last values, the time of the answer, and the error |
| `notion_seen_pages`     | The pages that the user saw in the import window or refused as suggestions   |
| `chantier_refusals`     | The tickets that the user refused for a chantier                             |

- Only `chantiers` and `notion_database` are shared. The other tables are never shared.
- `chantier_pages` has the page ID as its key. Thus, its values stay correct when a pull replaces a chantier.
- `chantier_refusals` also uses the page ID, for the same reason.
- `notion_database_state` has the ID of the database as its key. Thus, the filters return with the database.
- `chantier_pages` also has the pages to suggest. Their last values are the only data that todai keeps about them.
- A backup contains all these tables. The token stays in the Keychain.

## Reading Notion

todai uses the current token of the workspace and API version `2026-03-11`.

| Request                         | Use                                                                          |
| ------------------------------- | ---------------------------------------------------------------------------- |
| `POST /search`                  | The databases that the token can read, by title                              |
| `GET /databases/{id}`           | The database at an address that the user pasted                              |
| `GET /data_sources/{id}`        | The columns and their options. todai asks for them before it reads the pages |
| `POST /data_sources/{id}/query` | The pages of the database, in groups of 100                                  |
| `GET /pages/{id}`               | A linked page that the query did not return, or the page at a pasted address |

- The query and the search use `POST`, but they do not change Notion. The client accepts `POST` only for these two paths.
- The query asks only for the selected columns, with `filter_properties`.
- Notion refuses this query if one of the columns does not exist. Thus, todai first reads the columns.
- If todai cannot read one of the pages, it tells the user that the list is not complete.
- Notion accepts about 3 queries each second for one connection. todai sends one request at a time.
- If Notion refuses a request because of its rate limit, todai waits as it does for the links.
- A query returns at most 10,000 pages. If a database has more pages, todai tells the user that the list is not complete.

### Quick check and full check

| Check | When                                                              | Contents                                          |
| ----- | ----------------------------------------------------------------- | ------------------------------------------------- |
| Quick | The user opens a page of chantiers, and then each 10 minutes      | The pages that changed since the last check       |
| Full  | The user selects "Refresh", or the last full check is one day old | All the pages, then each linked page not returned |

- The quick check filters on `last_edited_time`. Notion rounds this time to the minute, so todai starts one minute earlier.
- When the user opens a page, todai does no check if the last one is less than 5 minutes old.
- The refresh operates only while a page of chantiers is open.
- If the setup changed since the last check, the next check is a full check.
- A quick check also asks for each linked page that todai does not know. This occurs after a pull.
- If a full check stops before the end, todai keeps the pages that it read. The next check is then a full check.
- Notion does not document if a new rollup value changes `last_edited_time`. Thus, the number of tickets can be one day old.
- Notion does not return a page in the trash. Thus, todai finds a deleted page only at a full check.
- A database of 500 pages needs 6 requests for a full check: one for the columns, and 5 for the pages. This took from 4 to 9 seconds.
- A quick check of this database needs 2 requests and took about 1 second.
- The first setup needs 2 more requests: the search for the database and its columns. The search took about 1 second.

### Writing the values

- todai locks the database only to write, not during the requests.
- Before the write, todai checks the workspace, the connection, and the database. If one changed, it drops the result.
- The status, the type, the lead, the due day, and the number of tickets go to `chantier_pages`. They do not change the chantier.
- A new name or a new completion changes the chantier. It is then a change to push, as a change by the user.
- If two members refresh the same page, they get the same value. Thus, there is no conflict.
- todai never writes an empty name. An untitled page keeps its last name, or gets the name "Untitled".

### Completion

- When todai first finds a finished status, `completedAt` gets the time of the last change of the page.
- If the chantier is already complete, `completedAt` does not change.
- When the status is no longer a finished status, `completedAt` becomes empty.
- If a page has no status, or its status column does not exist, the completion does not change.
- The tickets of the chantier do not change.

## Import window

1. The user selects the database, its columns, and the finished statuses. todai asks this only the first time.
2. todai reads all the pages and shows their number while it reads.
3. The user filters the list by status, type, and lead, and searches by text. This operates locally.
4. The first filters are "Led by me" and the statuses that are not finished.
5. The user selects the chantiers and starts the import.

- The first filters hide most of the pages. Thus, a text also finds the pages that the filters hide, in a second group.
- "Led by me" uses the Notion user of the token. todai already knows this user. It is not available without a lead column.
- A page that is already in todai has a check mark and is not selectable.
- If an unlinked chantier has the same name, todai suggests to link it. The user can create a new chantier instead.
- The comparison of names ignores the case, and the spaces at the start and at the end.
- todai saves the filters at each import, but not the text. The next import starts with these filters.
- For each page, the window shows how many tickets of the user belong to it.
- In a workspace with a team, the window tells that the names go to the team folder.
- The import writes all the chantiers in one transaction.

## Suggestions

- A suggestion is a page that matches the saved filters, is not in todai, and is not in `notion_seen_pages`.
- When the user imports, all the pages that match the filters go to `notion_seen_pages`.
- Thus, todai does not suggest a page that the user did not select in the window.
- The check of the pages finds the suggestions. It needs no other request.
- "Review" opens the import window with these pages. "Dismiss" adds them to `notion_seen_pages`.
- The filters and the answers are local. Each member has their own suggestions.
- todai does not suggest a page if its chantier is deleted or unlinked.

## Matching tickets

- A database of tickets can have a relation to the database of chantiers.
- When todai reads the page of a ticket link, it also keeps the page IDs in its relations. It needs no other request.
- A page ID is unique in Notion. Thus, todai does not need the target of each relation.
- A ticket matches if one of its links has the page of the chantier in a relation.
- todai offers only the tickets that are not deleted and that have no chantier.
- A ticket can match two chantiers. todai offers it on both pages until the user adds it to one.
- If the user refuses a ticket for a chantier, todai keeps the answer in `chantier_refusals`.
- Notion gives at most 25 pages for each relation. For a ticket, this number is sufficient.
- A link that todai read before this change has no relation. todai gets it at the next refresh of the link.

## Screens

### List of chantiers

| Part        | Contents                                                                              |
| ----------- | ------------------------------------------------------------------------------------- |
| Header      | "Import from Notion", and "New chantier"                                              |
| Notion line | The name of the database, the time of the last check, "Refresh", and the setup button |
| Suggestions | The number and the names of the new chantiers, "Dismiss", and "Review"                |
| Sections    | One for each status that is not finished, in the order of Notion                      |
| Other       | "No status", then "Only in todai"                                                     |
| Finished    | All the complete chantiers. This section is closed at first                           |

- A row shows the color, the name, the type, the lead, the due day, and the progress in todai.
- The progress bar shows the completed tickets, then the tickets in progress with stripes. The text gives the two numbers.
- A ticket is in progress if it is started and not complete, as in the column "Doing" of the board.
- The page of a chantier shows the same bar.
- A due day in the past is red, unless the chantier is complete.
- A section without chantiers is not visible.
- If the workspace has no Notion database, the list has its current sections, "In progress" and "Completed".
- If Notion is not connected, "Import from Notion" opens the connection window first.

### Page of a chantier

- The header of a linked chantier has "Open in Notion" and "Edit". It has no "Complete" button.
- Under the name, the page shows the values with the names of the Notion columns. It does not show a column without a value.
- "Edit" changes the color and the notes. It also has "Remove the link to Notion".
- For an unlinked chantier, "Edit" also has "Link to a Notion page". This button needs a selected database.
- The offer of matching tickets has "Add all" and "Choose". "Choose" shows each ticket with a check box.

### Messages

| Case                                       | Message and actions                                            |
| ------------------------------------------ | -------------------------------------------------------------- |
| No connection to Notion                    | The time of the values, and "Try again"                        |
| Notion refuses the token                   | The time of the values, and "Open Integrations"                |
| The page is not available                  | "Remove the link", or "Delete" the chantier                    |
| The status column does not exist           | "Select a column"                                              |
| Finished in Notion with incomplete tickets | The number of these tickets, until the user closes the message |
| Database shared by the team, no connection | The shared values stay visible, and "Connect"                  |

If the user closes the message about incomplete tickets, todai keeps the answer on this computer.
The offer at the end of a sprint operates in the same way.

A page is not available if it is in the trash or in a different database.
It is also not available if the token cannot read it.
todai cannot always tell the difference, because Notion gives the same answer for a deleted page and a private page.

## Implementation

| Module                                       | Contents                                                 |
| -------------------------------------------- | -------------------------------------------------------- |
| `src-tauri/src/notion/client.rs`             | Search, queries with pages, and the two `POST` paths     |
| `src-tauri/src/notion/snapshot.rs`           | People, date, number, and relation columns in the schema |
| `src-tauri/src/notion/chantiers.rs`          | The values of a chantier from a page. It has no database |
| `src-tauri/src/commands/chantiers.rs`        | Setup, import, and links                                 |
| `src-tauri/src/commands/chantier_refresh.rs` | Refresh and suggestions                                  |
| `src-tauri/src/team/files.rs`                | `notion.json` and `notionPageId`                         |
| `src-tauri/src/team/merge.rs`                | The rule for the name of a linked chantier               |
| `src-tauri/src/team/store.rs`                | The new file and field, and the duplicates after a pull  |
| `src-tauri/src/team/summary.rs`              | The new file and field in the text of a pull request     |
| `src/lib/domains/planning/`                  | The list, the page, the import window, and the messages  |
| `src/lib/domains/tickets/`                   | The offer of matching tickets                            |

- The frontend domain `planning` uses no other domain. The routes give it the connection state and the text of each problem.
- The refresh of chantiers and the refresh of links use the same queue. Thus, they do not send requests at the same time.

## Alternatives

- **Write the status to Notion.** Refused by the user. It needs permissions, and it can overwrite the work of a teammate.
- **Import all the pages that match the filters.** Refused by the user. The list of the team would change without a decision.
- **Share the status and the due day in the team files.** Each change in Notion would then be a change to push.
- **Keep the name local.** A teammate without a Notion connection would then see a chantier without a name.
- **Webhooks of Notion.** They need a server, and todai has no server.

## Assumptions to confirm

- No team uses the team files yet. If a team uses them, this change needs `formatVersion` 2.
- One Notion database is sufficient for the chantiers of a workspace.
- The token of a user can read the database, its people, and its rollups. Step 2 of the tasks checks this.
