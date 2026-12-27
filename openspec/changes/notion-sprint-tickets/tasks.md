# Tasks

## Method

- Each step passes the frontend tests, the Rust tests, the type check, and the lint.
- Each scenario of the specifications has a test, or a manual check in step 6.
- The tests use a fake Notion server. They contain no data from a real Notion workspace.

| Step | Contents                           | Depends on |
| ---- | ---------------------------------- | ---------- |
| 0    | Preparation                        | -          |
| 1    | Local storage and team files       | 0          |
| 2    | Sprint and chantier of a ticket    | 1          |
| 3    | Start, stop, and added chantiers   | 2          |
| 4    | Checks                             | 3          |
| 5    | Screens                            | 4          |
| 6    | Measures, documentation, and check | 5          |

After step 5, the user can work with a synced sprint.

## 0. Preparation

- [x] 0.1 Confirm that no team uses the team files. If a team uses them, change `formatVersion`.
- [x] 0.2 Check with a real Notion database that a query can filter on one sprint, without a person. Only read.

## 1. Local storage and team files

- [x] 1.1 Add the migration `2026-12-22_09-sprint_tickets/up.sql`.
- [x] 1.2 Add `syncTickets` of a sprint and `fromSprint` of a chantier to the team files, with their validation.
- [x] 1.3 Merge the two fields, and the sprint and the chantier of a synced ticket.
- [x] 1.4 Apply the rules for duplicates to the two fields.
- [x] 1.5 Add the two fields to the text of the pull request and to the conflict window.

## 2. Sprint and chantier of a ticket

- [x] 2.1 Calculate the sprint of a ticket from the synced sprints of its page and from the date.
- [x] 2.2 Calculate the chantier of a ticket, and give the pages of the chantiers to add.
- [x] 2.3 Keep a ticket synced while a synced chantier or a synced sprint has its page.
- [x] 2.4 Do not count a sprint from Notion as a value of the user.
- [x] 2.5 Refuse a change of the sprint of a placed ticket before the end of the sprint.
- [x] 2.6 Test each line of the tables of `design.md` about the sprint and the chantier.

## 3. Start, stop, and added chantiers

- [x] 3.1 Query the tickets of one sprint for all the people, with their pull requests.
- [x] 3.2 Give a scope to the commands of the synchronization: a chantier or a sprint.
- [x] 3.3 Read the unknown chantiers, one page at a time or from the full database.
- [x] 3.4 Add the chantiers with their mark, in the same transaction as the tickets.
- [x] 3.5 Remove the mark after each action of `design.md`, and delete the empty added chantiers.
- [x] 3.6 Stop the synchronization, and count the tickets for the stop window.
- [x] 3.7 Stop the synchronization when the sprint database, the ticket database, or the link goes away.

## 4. Checks

- [x] 4.1 Add the quick check and the full check of a sprint.
- [x] 4.2 Do a full check after the start and after the end of a sprint.
- [x] 4.3 Do no check and no links check for an ended sprint after its last full check.
- [x] 4.4 Move the tickets also after the links check and after the check of the sprints.
- [x] 4.5 Count the tickets that continue, that are deleted, and that Notion does not give.
- [x] 4.6 Remove the offers that a synced sprint replaces, and change the message at the end of a sprint.

## 5. Screens

- [x] 5.1 Add the switch, the start window, and the stop window to the page of a sprint.
- [x] 5.2 Show the messages of `design.md` on the page of a sprint.
- [x] 5.3 Make the sprint of a placed ticket read-only in the window, in the menu, and in the rows.
- [x] 5.4 Add the filter "Mine" with its progress, and the sort of the sprints.
- [x] 5.5 Show 50 tickets at first in each long list and in each column of the board.
- [x] 5.6 Add the section "From the sprints" and "Move to my chantiers".
- [x] 5.7 Put the added chantiers last in the menus, and keep them selectable in the import window.
- [x] 5.8 Offer to synchronize the next sprint.

## 6. Measures, documentation, and check

- [x] 6.1 Measure the start and the page of a sprint with 600 tickets.
- [x] 6.2 Measure the application with 10,000 tickets and 500 chantiers. Tell the user if a page needs more than 0.5 seconds.
- [x] 6.3 Measure a push and a pull with 700 new files, with a simulated GitHub. The user skipped the test on GitHub.
- [x] 6.4 Document the feature and its requests in the README.
- [ ] 6.5 Do a manual check of all the screens with a real Notion database.
- [ ] 6.6 Merge the specifications into `openspec/specs/` and archive this change after the release.
