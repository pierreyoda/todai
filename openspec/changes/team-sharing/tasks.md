# Tasks

Do not start before the approval of the specifications. Each section leaves the application usable.

## 1. Local storage

- [ ] 1.1 Decide if the workspace encryption goes to `main` first. It changes the same files.
- [ ] 1.2 Replace the workspace migrations with one initial schema and a new `application_id`.
- [ ] 1.3 Refuse previous workspaces and backups with a clear message. Test that their files do not change.
- [ ] 1.4 Rename `todos` to `tickets` in the schema, the commands, and the frontend.
- [ ] 1.5 Replace `completed` with `completedAt`.

## 2. Ticket planning

- [ ] 2.1 Make the day optional in the commands, the query keys, and the types.
- [ ] 2.2 Replace the order of each day with one order for the workspace.
- [ ] 2.3 Add the commands for sprints and chantiers.
- [ ] 2.4 Add the backlog, sprint, and chantier pages, with the list and the board.
- [ ] 2.5 Add the sprint and the chantier to the ticket form.
- [ ] 2.6 Add the offer to move incomplete tickets at the end of a sprint.
- [ ] 2.7 Refresh link statuses in the views that have no day.
- [ ] 2.8 Open search results that have no day.

## 3. Team files

- [ ] 3.1 Add the types of the files, with constant field order and strict validation.
- [ ] 3.2 Convert between SQLite and the files. Test that a round trip gives the same bytes.
- [ ] 3.3 Add the examples of `design.md` as test files.

## 4. Merge

- [ ] 4.1 Store the base content and the revision of each file in SQLite.
- [ ] 4.2 Add the merge by field, without network or database access. Test each row of the table in `design.md`.
- [ ] 4.3 Store the conflicts until the user resolves them.

## 5. Pull and push

- [ ] 5.1 Add the storage contract, with a memory storage for tests.
- [ ] 5.2 Add the contract tests. Each storage must pass them.
- [ ] 5.3 Add the pull, in one transaction and after a backup.
- [ ] 5.4 Add the push. Test an interruption and a change by a teammate.
- [ ] 5.5 Test two workspaces that share one folder.

## 6. GitHub storage

- [ ] 6.1 Add the read operations to the GitHub client: files of one commit, visibility, and permissions.
- [ ] 6.2 Add the commit on the branch of todai, with one or two parents.
- [ ] 6.3 Add the pull request: open, update, merge, and read its state.
- [ ] 6.4 Store the proposed content of each file. Test a change after a proposal.
- [ ] 6.5 Add the text of the pull request. Test `@name` and `fixes #12` in titles.
- [ ] 6.6 Test two teammates at the same time, a closed pull request, and a commit of a reviewer.

## 7. Team interface

- [ ] 7.1 Add the migration of the app database for the team link and the storage settings.
- [ ] 7.2 Add the settings to create, join, change, and remove a team link.
- [ ] 7.3 Add the pull and push actions, with "Merge now" and "Request a review".
- [ ] 7.4 Add the status, with the changes in review and the link to the pull request.
- [ ] 7.5 Add the conflict window.
- [ ] 7.6 Add the assignee to the ticket form, and a filter by assignee.

## 8. Shared notes

- [ ] 8.1 Add the shared state of a note, private by default.
- [ ] 8.2 Show the notes of teammates as read-only.
- [ ] 8.3 Test that a push never publishes a private note.
- [ ] 8.4 Tell the author when the storage keeps previous versions.

## 9. Release

- [ ] 9.1 Document how to prepare a private GitHub repository, its access, and its rules.
- [ ] 9.2 Test a pull and a push with a real private repository, with and without required reviews.
- [ ] 9.3 Merge the specifications into `openspec/specs/` and archive this change.
