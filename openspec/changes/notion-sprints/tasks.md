# Tasks

## Method

- Each step passes the frontend tests, the Rust tests, the type check, and the lint.
- Each step is one commit.
- Each scenario of the specifications has a test, or a manual check in step 6.
- The tests use a fake Notion server. They contain no data from a real Notion workspace.

| Step | Contents                           | Depends on |
| ---- | ---------------------------------- | ---------- |
| 1    | Local storage and team files       | -          |
| 2    | Reading the sprint database        | 1          |
| 3    | Setup, sprints, and checks         | 2          |
| 4    | Screens                            | 3          |
| 5    | Offer to move tickets              | 4          |
| 6    | Messages, documentation, and check | 5          |

After step 4, the user can plan in the sprints of Notion.

## 1. Local storage and team files

- [x] 1.1 Add the migration `2026-12-22-07-notion_sprints/up.sql`.
- [x] 1.2 Add `sprints` and `notionPageId` to the team files, with their validation.
- [x] 1.3 Keep the most recent name and days of a linked sprint in a merge.
- [x] 1.4 Remove the duplicates in the transaction of a pull.
- [x] 1.5 Add the new fields to the text of the pull request and to the conflict window.

## 2. Reading the sprint database

- [x] 2.1 Find the sprint database through the relations of the chantiers and of the tickets.
- [x] 2.2 Suggest the start column and the end column.
- [x] 2.3 Convert a page to the values of a sprint, without a database.
- [x] 2.4 Query all the pages of the sprint database.

## 3. Setup, sprints, and checks

- [x] 3.1 Add the commands for the setup, its suggestions, and its result before the confirmation.
- [x] 3.2 Update, link, and create the sprints in one transaction.
- [x] 3.3 Add the check, with its times, its queue, and its problems.
- [x] 3.4 Decide for each page that a check does not return.
- [x] 3.5 Refuse the changes to the values from Notion in the commands.
- [x] 3.6 Remove the links when the user stops, or when the chantier database changes.

## 4. Screens

- [x] 4.1 Add the setup window and its button.
- [x] 4.2 Add the Notion line with the last check, "Refresh", and the problems.
- [x] 4.3 Make the name and the days read-only, with "Open in Notion".
- [x] 4.4 Hide the linked sprints that ended without a ticket and without a goal.
- [x] 4.5 Show the message for a page that is gone.
- [x] 4.6 Start the daily check on each page.

## 5. Offer to move tickets

- [x] 5.1 Calculate the sprint of each ticket, and the offers.
- [x] 5.2 Read the tickets of the user in the current sprint and in the next three.
- [x] 5.3 Show the offer on the page of the sprints and on the page of a sprint.
- [x] 5.4 Keep the refusals.
- [x] 5.5 Join the offer with the message at the end of a sprint.

## 6. Messages, documentation, and check

- [x] 6.1 Add the messages of `design.md`.
- [x] 6.2 Document the feature and its requests in the README.
- [x] 6.3 Read a real sprint database, and measure a check. Only read.
- [ ] 6.4 Do a manual check of all the screens with a real Notion database.
- [ ] 6.5 Merge the specifications into `openspec/specs/` and archive this change after the release.
