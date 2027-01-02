# Tasks

## Method

- Each step passes the frontend tests, the Rust tests, the type check, and the lint.
- Each scenario of the specifications has a test, or a manual check in step 6.
- The tests use a fake Notion server. They contain no data from a real Notion workspace.

| Step | Contents                           | Depends on |
| ---- | ---------------------------------- | ---------- |
| 0    | Preparation                        | -          |
| 1    | Local storage and team files       | 0          |
| 2    | Reading the tickets of a chantier  | 0          |
| 3    | Setup, start, and stop             | 1, 2       |
| 4    | Checks                             | 3          |
| 5    | Screens                            | 4          |
| 6    | Messages, documentation, and check | 5          |

Steps 1 and 2 can run at the same time. After step 5, the user can work with synced tickets.

## 0. Preparation

- [x] 0.1 Confirm that no team uses the team files. If a team uses them, change `formatVersion` to 2.
- [x] 0.2 Check with a real Notion database that a query can filter on the relation. Only read.

## 1. Local storage and team files

- [x] 1.1 Add the migration `2026-12-22_05-synced_tickets/up.sql`.
- [x] 1.2 Add `tickets`, `syncTickets`, and `notionPageId` to the team files, with their validation.
- [x] 1.3 Calculate the ID of a synced ticket and of its link from the page.
- [x] 1.4 Keep the most recent title and weight of a synced ticket in a merge.
- [x] 1.5 Remove the duplicates in the transaction of a pull.
- [x] 1.6 Add the new fields to the text of the pull request and to the conflict window.

## 2. Reading the tickets of a chantier

- [x] 2.1 Query the pages of one chantier, with the filter on the relation.
- [x] 2.2 Read the two sides of a relation, and suggest the ticket database and its columns.
- [x] 2.3 Convert a page to the values of a ticket, without a database.
- [x] 2.4 Keep the IDs of the people of the selected column.
- [x] 2.5 Suggest the pull request column, and add it to the setup in the team files.
- [x] 2.6 Read the addresses of the pull requests of the tickets, and calculate the IDs of their links.

## 3. Setup, start, and stop

- [x] 3.1 Add the commands for the setup and its suggestions.
- [x] 3.2 Read the tickets before the start, and write them in one transaction.
- [x] 3.3 Sync the regular tickets that the user selected.
- [x] 3.4 Stop the synchronization, and delete the tickets that nobody used.
- [x] 3.5 Restore the tickets that the synchronization deleted, but not those that the user deleted.
- [x] 3.6 Add the links to the pull requests in the same transaction as the tickets.
- [x] 3.7 Stop the synchronization when the link of the chantier or the database goes away.

## 4. Checks

- [x] 4.1 Add the quick check and the full check of a chantier.
- [x] 4.2 Change the synced ticket after each read of its page, also from the links check.
- [x] 4.3 Decide for each page that a full check does not return.
- [x] 4.4 Drop the result if the workspace, the connection, or the setup changed.
- [x] 4.5 Refuse the changes to the values from Notion in the commands, also the removal of its links.
- [x] 4.6 Add the new pull requests, and remove those that left the page.

## 5. Screens

- [x] 5.1 Add the switch, the start window with its setup, and the stop window.
- [x] 5.2 Show the status and the people in the rows, with the closed checkbox.
- [x] 5.3 Keep a synced ticket in its column of the board.
- [x] 5.4 Make the title, the status, and the chantier read-only, and the weight in the menu.
- [x] 5.5 Show only the synced tickets of the user in the backlog.
- [x] 5.6 Show no button to remove a link that comes from Notion.
- [x] 5.7 Add the setup to the integrations settings, and change the text about the completion.
- [x] 5.8 Sort the tickets by title or by status, with one window for the statuses of the workspace.

## 6. Messages, documentation, and check

- [x] 6.1 Add the messages of `design.md`.
- [x] 6.2 Document the feature and its requests in the README.
- [x] 6.3 Measure a start with more than 1,000 tickets, and the page of this chantier.
- [ ] 6.4 Do a manual check of all the screens with a real Notion database.
- [ ] 6.5 Merge the specifications into `openspec/specs/` and archive this change after the release.
