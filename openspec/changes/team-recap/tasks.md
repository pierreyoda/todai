# Tasks

## Method

- Each step passes the frontend tests, the Rust tests, the type check, and the lint.
- Each scenario of the specifications has a test, or a manual check in step 7.
- The tests use a fake Notion server and people who do not exist. They contain no data from a real Notion workspace.

| Step | Contents                       | Depends on |
| ---- | ------------------------------ | ---------- |
| 0    | Preparation                    | -          |
| 1    | People and local storage       | 0          |
| 2    | Selection in the settings      | 1          |
| 3    | Page, columns, by chantier     | 2          |
| 4    | By status, grid, and filter    | 3          |
| 5    | Team files                     | 1          |
| 6    | Messages of the team           | 2, 5       |
| 7    | Measures, documentation, check | 4, 6       |

After step 3, the user can work with Team Recap on one computer.
Before step 5, a push does not contain the selection.

## 0. Preparation

- [ ] 0.1 Test that the current version ignores `recap.json` in the team folder. A push must keep this file.
- [ ] 0.2 Test that the migration gives a name to the people of the current tickets, on a copy of the workspace.

## 1. People and local storage

- [ ] 1.1 Add the migration `013_team_recap.sql`, and fill `notion_people` from the current tickets.
- [ ] 1.2 Write the names of the people at each check of the tickets.
- [ ] 1.3 Give the list of the people, with their number of tickets in a sprint.
- [ ] 1.4 Add, remove, and move a recap person.
- [ ] 1.5 Find the same person on GitHub, and keep the correction of the user.

## 2. Selection in the settings

- [ ] 2.1 Create the domain `recap`, and add it to the architecture test.
- [ ] 2.2 Add the section "People in Team Recap", also for a workspace without a team.
- [ ] 2.3 Add the search, and the order with the pointer and with the keyboard.
- [ ] 2.4 Show the same person on GitHub, with its correction, and the team members out of the recap.

## 3. Page, columns, by chantier

- [ ] 3.1 Add the page and its link below "Chantiers" in the side panel, also when the panel is collapsed.
- [ ] 3.2 Give the tickets of a sprint with their people, in one command.
- [ ] 3.3 Calculate the columns, the total, the tickets out of the recap, and the unknown people.
- [ ] 3.4 Test each line of the table "Columns" of `design.md`.
- [ ] 3.5 Add the menu of the sprints, the checks, and the offer to synchronize a sprint.
- [ ] 3.6 Show the cards of the chantiers, in the order of `design.md`.
- [ ] 3.7 Add the selection of a chantier.
- [ ] 3.8 Show each case of the table "Empty page" of `design.md`.

## 4. By status, grid, and filter

- [ ] 4.1 Add the layout "By status".
- [ ] 4.2 Add the layout "Grid", with its fixed row and its fixed column.
- [ ] 4.3 Add "Only in progress", and keep the layout and the filter on the computer.
- [ ] 4.4 Open the window of a ticket, and its page in Notion.

## 5. Team files

- [ ] 5.1 Add `recap.json` with its validation.
- [ ] 5.2 Read it and write it in the workspace, at a pull and at a push.
- [ ] 5.3 Merge the people, their order, and their GitHub usernames.
- [ ] 5.4 Test each line of the table "Merge" of `design.md`.

## 6. Messages of the team

- [ ] 6.1 Show the change in the preview and in the text of the pull request.
- [ ] 6.2 Tell in the section that the next push shares the names.

## 7. Measures, documentation, check

- [ ] 7.1 Measure the page with 1,000 tickets, 35 people, and 100 chantiers. Tell the user if it needs more than 0.5 seconds.
- [ ] 7.2 Look at the page with a small window, with the keyboard, and with reduced motion.
- [ ] 7.3 Document the feature in the README, with the data that the team folder gets.
- [ ] 7.4 Do a manual check of all the screens with a real Notion database.
- [ ] 7.5 Merge the specifications into `openspec/specs/` and archive this change after the release.
