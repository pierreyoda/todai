# Tasks

## Method

- Each step is one pull request to `feature/team-synchronization`. All the steps go before the merge into `main`.
- Each step passes the frontend tests, the Rust tests, the type check, and the lint.
- Each scenario of the specifications has a test, or a manual check in step 7.
- The tests use a fake Notion server. They contain no data from a real Notion workspace.

| Step | Contents                           | Depends on |
| ---- | ---------------------------------- | ---------- |
| 0    | Preparation                        | -          |
| 1    | Local storage and team files       | 0          |
| 2    | Reading a Notion database          | 0          |
| 3    | Setup and import                   | 1, 2       |
| 4    | Refresh and suggestions            | 3          |
| 5    | List and page of a chantier        | 4          |
| 6    | Matching tickets                   | 5          |
| 7    | Messages, documentation, and check | 6          |

Steps 1 and 2 can run at the same time. After step 5, the user can work with Notion chantiers.

## 0. Preparation

- [x] 0.1 Confirm that no team uses the team files. If a team uses them, change `formatVersion` to 2.
- [x] 0.2 Confirm that one database for each workspace is sufficient.

## 1. Local storage and team files

- [x] 1.1 Add the migration `2026-12-22-02-notion_chantiers/up.sql` with the column and the five tables.
- [x] 1.2 Add `notion.json` and `notionPageId` to the team files, with their validation.
- [x] 1.3 Calculate the ID of an imported chantier from its page.
- [x] 1.4 Keep the most recent name of a linked chantier in a merge.
- [x] 1.5 Remove the duplicates in the transaction of a pull, and move their tickets.
- [x] 1.6 Add the new file and field to the text of the pull request and to the conflict window.
- [x] 1.7 Test two members who import the same page, and a link against an import.

## 2. Reading a Notion database

- [x] 2.1 Add the search and the query to the client. Refuse `POST` for all other paths.
- [x] 2.2 Read all the groups of 100 pages, and tell if the list is not complete.
- [x] 2.3 Read the people, date, number, and relation columns, and the order of the statuses.
- [x] 2.4 Convert a page to the values of a chantier, without a database.
- [x] 2.5 Check with a real Notion database that the token can read the people and the rollups. Only read.

## 3. Setup and import

- [x] 3.1 Add the commands for the setup, the list of pages, and the import.
- [x] 3.2 Suggest the columns and the finished statuses.
- [x] 3.3 Use the finished statuses for the ticket links to the same database.
- [x] 3.4 Make the import window with its filters and its selection.
- [x] 3.5 Suggest the link to an unlinked chantier with the same name.
- [x] 3.6 Restore a deleted chantier when the user imports its page again.
- [x] 3.7 Tell the user that the names go to the team folder.

## 4. Refresh and suggestions

- [x] 4.1 Add the quick check and the full check.
- [x] 4.2 Change the name and the completion of the chantiers. Keep the other values local.
- [x] 4.3 Find the pages that are not available.
- [x] 4.4 Drop the result if the workspace, the connection, or the database changed.
- [x] 4.5 Find the suggestions, and keep the answers of the user.

## 5. List and page of a chantier

- [x] 5.1 Group the list by status, with "Only in todai" and the closed "Finished" section.
- [x] 5.2 Add the Notion line, the suggestions, and "Refresh".
- [x] 5.3 Show the values from Notion on the page of a chantier, with "Open in Notion".
- [x] 5.4 Limit the edit window of a linked chantier to its color and its notes.
- [x] 5.5 Link a chantier by address, and remove a link.

## 6. Matching tickets

- [x] 6.1 Keep the relation to the chantiers when todai reads the page of a ticket link.
- [x] 6.2 Offer the matching tickets on the page of the chantier.
- [x] 6.3 Keep the refused tickets in the local table.
- [x] 6.4 Show the number of matching tickets in the import window.

## 7. Messages, documentation, and check

- [x] 7.1 Add the messages of `design.md`.
- [x] 7.2 Document the feature and its requests in the README.
- [ ] 7.3 Do a manual check of all the screens with a real Notion database.
- [x] 7.4 Measure the time and the number of requests of an import window and of a full check.
- [ ] 7.5 Merge the specifications into `openspec/specs/` and archive this change after the release.
