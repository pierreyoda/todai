# Tasks

## 1. Storage and team files

- [x] 1.1 Add the migration `2026-12-23_03-sprint_teams/up.sql`.
- [x] 1.2 Add `teams` and `teamPeople` to the file of a sprint, with their validation.
- [x] 1.3 Merge the two fields, also for duplicate sprints.
- [x] 1.4 Add the two fields to the text of the pull request and to the conflict window.

## 2. Tickets

- [x] 2.1 Apply the teams when todai calculates the sprint of a ticket.
- [x] 2.2 Test each line of the table "Tickets of a sprint" of `design.md`.
- [x] 2.3 Ask Notion for the team column, and tell when it is not there.
- [x] 2.4 Do a full check after a change of the teams.
- [x] 2.5 Add the member to `teamPeople` at a check.

## 3. Window

- [x] 3.1 Read the teams with their number of tickets.
- [x] 3.2 Add the step of the teams before the numbers of the start window.
- [x] 3.3 Show the teams on the page of a sprint, and let the user change them.
- [x] 3.4 Tell what the change removes before the user confirms it.

## 4. Documentation and check

- [x] 4.1 Document the teams in the README.
- [x] 4.2 Look at the window with a small size and with the keyboard.
- [ ] 4.3 Do a manual check with a real Notion database.
- [ ] 4.4 Merge the specifications into `openspec/specs/` and archive this change after the release.
