# Tasks

This plan covers the synchronization with GitHub. Amazon S3 is a later change.

## Method

- Each step is one pull request to `feature/team-synchronization`. Do not merge this branch into `main` before step 11.
- `main` stays usable with the current workspaces until their data is transferred.
- Each step passes the frontend tests, the Rust tests, the type check, and the lint.
- Each scenario of the specifications has a test, or a manual check in step 11.

| Step | Contents                                   | Depends on |
| ---- | ------------------------------------------ | ---------- |
| 0    | Preparation                                | -          |
| 1    | New local schema                           | 0          |
| 2    | Rename to "ticket"                         | 1          |
| 3    | Optional day, one order, backlog           | 2          |
| 4    | Team files and merge                       | 1          |
| 5    | Synchronization engine                     | 4          |
| 6    | GitHub storage                             | 5          |
| 7    | Team link                                  | 3, 6       |
| 8    | Pull, push, and conflicts in the interface | 7          |
| 9    | Sprints and chantiers                      | 3          |
| 10   | Shared notes                               | 8          |
| 11   | Check with a real repository, and release  | 8, 9, 10   |

Steps 4 to 6 contain only Rust. They can run at the same time as steps 2, 3, and 9.
After step 8, a team can share tickets. Steps 9 and 10 add to it.

## 0. Preparation

- [x] 0.1 Decide if the workspace encryption goes first. Decision: no. It is a later change, on the new schema.
- [x] 0.2 Add `tauri.dev.conf.json` with a different identifier. Without it, a development build migrates the real app database.
- [x] 0.3 Document the command that starts the development build with this file.

## 1. New local schema

Goal: the final schema for all the steps, without a visible change.

- [x] 1.1 Replace the 13 workspace migrations with one initial schema and the `application_id` `TDW2`.
- [x] 1.2 Add `tickets`, with an optional `day`, `sprint_id`, `chantier_id`, `assignee`, `created_by`, and `updated_by`.
- [x] 1.3 Add `sprints`, `chantiers`, `members`, `team_notes`, and the `shared` flag of `notes`.
- [x] 1.4 Add `sync_files` and `sync_conflicts`.
- [x] 1.5 Remove the `completed` column. The commands calculate it from `completed_at`.
- [x] 1.6 Separate the added address of a link from its current address in GitHub or Notion.
- [x] 1.7 Identify a previous workspace with a read-only connection. Return a specific error.
- [x] 1.8 Test that a previous workspace and a previous backup keep the same bytes, also with a WAL file.
- [x] 1.9 Show a clear message in the workspace picker and in the backup list.

Covers: New schema, Previous workspaces.

## 2. Rename to "ticket"

Goal: a mechanical change, without a change of behavior.

- [x] 2.1 Rename the Rust types, modules, and commands.
- [x] 2.2 Rename `domains/todos` to `domains/tickets`, its types, and its query keys.
- [x] 2.3 Rename the texts of the interface. Keep the name of the application.
- [x] 2.4 Update `ARCHITECTURE.md` and the architecture test.

## 3. Optional day, one order, backlog

- [x] 3.1 Give `list_tickets` a scope instead of a day. A scope is a day, the backlog, a sprint, or a chantier.
- [x] 3.2 Use the same scope for the refresh of link statuses.
- [x] 3.3 Let `update_ticket` remove the day, the sprint, the chantier, and the assignee.
- [x] 3.4 Calculate positions in all the workspace. Give new positions to tickets with equal positions before a move.
- [x] 3.5 Keep the position when the day changes.
- [x] 3.6 Replace the refresh of the cache by day with a refresh of all the ticket lists.
- [x] 3.7 Replace `createDayTickets(day)` with a state for a scope. Use it in the list and the board.
- [x] 3.8 Make the day optional in the form and the menu. Add the action "Remove the day".
- [x] 3.9 Add the backlog page and its link in the side panel.
- [x] 3.10 Show the search results without a day in their own section. Open them in the ticket window.

Covers: Optional day, Backlog, One order, Search without a day.

## 4. Team files and merge

Goal: pure Rust code, with no network and no interface.

- [x] 4.1 Add the types of the files, with strict validation, constant field order, and one field on each line.
- [x] 4.2 Add the paths, the check of the ID in the file name, and the check of `formatVersion`.
- [x] 4.3 Refuse a path that leaves the team folder, and a login that is not a GitHub username.
- [x] 4.4 Convert between SQLite and the files. Test that a round trip gives the same bytes.
- [x] 4.5 Keep references to unknown sprints, chantiers, and tags.
- [x] 4.6 Add the merge by field. Test each row of the table in `design.md`.
- [x] 4.7 Add the rule for the proposed values, also for each tag and each link.

Covers: Folder structure, Constant content, Format version, Deleted items, Incorrect files, Merge by field.

## 5. Synchronization engine

Goal: a complete synchronization between two workspaces in memory.

- [x] 5.1 Add the storage contract, the memory storage, and the contract tests.
- [x] 5.2 Find the local changes from the base. Ignore a difference only in `updatedAt` or `updatedBy`.
- [x] 5.3 Add the pull: read, merge again with the current data, and write in one transaction.
- [x] 5.4 Add the push: pull, stop on a conflict, publish, and try again after a refusal.
- [x] 5.5 Store the conflicts, and update them at each pull. Apply the selection of the user.
- [x] 5.6 Store the proposed content, and process an accepted or a rejected proposal.
- [x] 5.7 Add the backup kinds `pre_pull` and `pre_discard`, with a migration of the app database.
- [x] 5.8 Test an edit and a change of workspace during a request.
- [x] 5.9 Test that no request contains a private note, a token, or a link status.

Covers: Private data, Same behavior for all storages, Conditional changes, Manual pull, Manual push, No silent overwrite, Conflicts, Local use.

## 6. GitHub storage

- [x] 6.1 Let the current GitHub client send REST requests. Share the token, the rate limit, and the errors with GraphQL.
- [x] 6.2 Add errors for a refused access, a missing repository, and a necessary SSO authorization.
- [x] 6.3 Add a fake GitHub for tests, with trees, commits, branches, and pull requests.
- [x] 6.4 Read the repository: visibility, write access, default branch, and permitted merge methods.
- [x] 6.5 Read the files of one commit, in groups. Process a truncated list.
- [x] 6.6 Create the commit and the branch, with one or two parents. Never force the branch.
- [x] 6.7 Open, update, and merge the pull request. Send an explicit commit message.
- [x] 6.8 Find the difference between a rule that refuses the merge and a team branch that moved.
- [x] 6.9 Merge the commits that a reviewer added to the branch.
- [x] 6.10 Write the description. Test `@name`, `#12`, `owner/repo#12`, and issue addresses in titles.
- [x] 6.11 Pass the contract tests, and test two teammates at the same time.

Covers: Existing sign-in, Private GitHub repository, Push through a pull request, Commits of other people, Text of the pull request.

## 7. Team link

- [x] 7.1 Add the `team_links` table to the app database, with the login of the link.
- [x] 7.2 Add the commands to check a repository, and to create, join, move, and remove a link.
- [x] 7.3 Find the team folders of a repository, to propose them when the user joins.
- [x] 7.4 Add the team settings page, with the confirmation of the shared scope.
- [x] 7.5 Tell the user if all the members of a company can read the repository.
- [x] 7.6 Stop the synchronization if the GitHub account is not the account of the link.
- [x] 7.7 Add the assignee to the ticket form, the list, and the board. Add a filter by assignee.

Covers: Link a workspace, Confirm the shared scope, GitHub identity, Check of the storage, Change of location, Remove a link, Assignee.

## 8. Pull, push, and conflicts in the interface

- [x] 8.1 Add the status and the pull and push actions to the side panel.
- [x] 8.2 Save the open drafts before a pull. Refresh all the data of the workspace after it.
- [x] 8.3 Add the push window: changed items, "Merge now" or "Request a review", and reviewers.
- [x] 8.4 Confirm a merge that includes changes in review.
- [x] 8.5 Show the pull request that is open, out of date, or closed. Add the action to discard the changes.
- [x] 8.6 Add the conflict window, with the two values and the author of the change.
- [x] 8.7 Show the incorrect files, with their path and the cause.

Covers: Merge choice, Changes in review, Closed pull requests, Synchronization status.

## 9. Sprints and chantiers

The files and the synchronization support them from step 4. This step adds the interface.

- [x] 9.1 Add the commands for sprints and chantiers.
- [x] 9.2 Add the `planning` domain, with its forms and its lists.
- [x] 9.3 Add the sprint page and the chantier page, with the list and the board.
- [x] 9.4 Add the sprint and the chantier to the ticket form and the menu.
- [x] 9.5 Add the offer to move incomplete tickets at the end of a sprint.

Covers: Sprints, End of a sprint, Chantiers.

## 10. Shared notes

- [x] 10.1 Add the action to share a note, and show its state.
- [x] 10.2 Convert the shared notes to the files of each month, and merge them by day.
- [x] 10.3 Show the notes of teammates as read-only, in the pages of notes and in the calendar.
- [x] 10.4 Tell the author that GitHub keeps previous versions.
- [x] 10.5 Keep a private copy when the author stops sharing on a different computer.

Covers: Private by default, Stop sharing, Notes of teammates, Two computers.

## 11. Check and release

- [ ] 11.1 Test with a real private repository and two accounts, with and without required reviews.
      Done with one account and no required reviews. The other part needs a second account and a paid GitHub plan.
- [x] 11.2 Test a first push of 2,000 tickets, and measure its time and its number of requests.
- [x] 11.3 Document how to prepare the repository, its access, and its rules.
- [ ] 11.4 Do the later change that transfers the current workspaces. It is necessary before the merge into `main`.
- [ ] 11.5 Merge the specifications into `openspec/specs/` and archive this change.
