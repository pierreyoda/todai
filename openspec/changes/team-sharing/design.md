# Design: team folder in a storage

## Decisions

| Subject        | Decision                                                                                |
| -------------- | --------------------------------------------------------------------------------------- |
| Day            | Optional, and the same for all the team                                                 |
| Ticket storage | One file for each ticket, in the folder of its creation month                           |
| Conflicts      | Merge by field. Ask the user if both sides changed the same field                       |
| Storage        | A private GitHub repository. Amazon S3 is a later change                                |
| Push to GitHub | Through a pull request. The user selects "Merge now" or "Request a review" at each push |
| Shared scope   | The whole workspace                                                                     |
| Planning       | At most one sprint and at most one chantier. They are independent                       |
| Notes          | Local by default. The author shares each note                                           |
| Assignee       | At most one                                                                             |

## Folder structure

```text
<team>/
  team.json
  members/<login>.json
  tags/<id>.json
  sprints/<id>.json
  chantiers/<id>.json
  tickets/<YYYY-MM>/<id>.json
  notes/<login>/<YYYY-MM>.json
```

- `<login>` is the GitHub username in lowercase.
- `<id>` is a UUIDv7.
- The month of a ticket is the UTC month of `createdAt`. It never changes, so the file never moves.
- The month of a note is the month of its day.

## Files

### `team.json`

```json
{
  "formatVersion": 1,
  "id": "0194a0c0-0000-7000-8000-000000000001",
  "name": "Product team",
  "createdAt": "2026-12-21T21:18:00Z"
}
```

If `formatVersion` is newer than the application supports, todai refuses the pull and the push.

### `members/<login>.json`

Each member writes only their own file. The assignee list comes from these files.

```json
{
  "login": "octocat",
  "githubId": 583231,
  "name": "The Octocat"
}
```

### `tags/<id>.json`

```json
{
  "id": "0194a0c0-0000-7000-8000-000000000002",
  "name": "Backend",
  "color": "#FF00AA",
  "createdAt": "2026-12-21T21:18:00Z",
  "updatedAt": "2026-12-21T21:18:00Z",
  "updatedBy": "octocat",
  "deletedAt": null
}
```

### `sprints/<id>.json`

`startDay` and `endDay` are inclusive.

```json
{
  "id": "0194a0c0-0000-7000-8000-000000000003",
  "name": "Sprint 12",
  "goal": "Ship the export",
  "startDay": "2027-01-04",
  "endDay": "2027-01-15",
  "createdAt": "2026-12-21T21:18:00Z",
  "updatedAt": "2026-12-21T21:18:00Z",
  "updatedBy": "octocat",
  "deletedAt": null
}
```

### `chantiers/<id>.json`

```json
{
  "id": "0194a0c0-0000-7000-8000-000000000004",
  "name": "New export engine",
  "description": "Markdown text",
  "color": "#3B82F6",
  "completedAt": null,
  "createdAt": "2026-12-21T21:18:00Z",
  "updatedAt": "2026-12-21T21:18:00Z",
  "updatedBy": "octocat",
  "deletedAt": null
}
```

### `tickets/<YYYY-MM>/<id>.json`

```json
{
  "id": "0194a0c0-0000-7000-8000-000000000005",
  "title": "Fix the export",
  "description": "Markdown text",
  "day": null,
  "sprintId": "0194a0c0-0000-7000-8000-000000000003",
  "chantierId": "0194a0c0-0000-7000-8000-000000000004",
  "assignee": "octocat",
  "tagIds": ["0194a0c0-0000-7000-8000-000000000002"],
  "links": [
    {
      "id": "0194a0c0-0000-7000-8000-000000000006",
      "url": "https://github.com/octocat/hello-world/pull/42",
      "createdAt": "2026-12-21T21:18:00Z"
    }
  ],
  "estimate": {
    "unit": "points",
    "value": 3
  },
  "urgent": false,
  "position": "80",
  "startedAt": null,
  "completedAt": null,
  "createdAt": "2026-12-21T21:18:00Z",
  "createdBy": "octocat",
  "updatedAt": "2026-12-21T21:18:00Z",
  "updatedBy": "octocat",
  "deletedAt": null
}
```

- `completedAt` replaces the `completed` flag. A ticket is complete when `completedAt` has a value.
- `position` is one order for all the team. If two positions are equal, the `id` decides.
- A change of the day, the sprint, or the chantier does not change `position`.
- The `url` of a link is the address that the user added. A new address from GitHub or Notion stays local.
- The type of a link comes from its URL. The file does not contain it.
- `tagIds` is in the order of the IDs. `links` is in the order of `createdAt`, then of the IDs.

### `notes/<login>/<YYYY-MM>.json`

The file contains only the shared notes. If the author stops sharing a note, the next push removes it.

```json
{
  "author": "octocat",
  "month": "2026-12",
  "notes": {
    "2026-12-21": {
      "content": "Markdown text",
      "createdAt": "2026-12-21T21:18:00Z",
      "updatedAt": "2026-12-21T21:18:00Z"
    }
  }
}
```

## Rules for all files

- A day is `YYYY-MM-DD`. A timestamp is UTC, in ISO 8601 format, with a precision of one second.
- An empty field is `null`. The field is always present.
- Each field and each element of a list is on its own line, with an indentation of two spaces.
- In this document, a short list is on one line. In the files, it is not.
- Each file ends with a line break.
- The order of the fields is constant. The same data always gives the same bytes.
- A file with a missing field or an unknown field is incorrect. Thus, a new field needs a new `formatVersion`.
- A deleted item keeps its file and has a `deletedAt` value. Thus, an old copy cannot restore it.
- If an ID refers to a missing or deleted item, todai ignores the reference.

## Data that stays local

- Notes that are not shared.
- The chantiers that the user dismissed. A pull still updates them.
- The statuses of the GitHub and Notion links.
- The Notion rules that define a completed page.
- The settings of the storage, such as the repository, the branch, and the folder.
- The pull request that is open, and the content that it proposes.
- Tokens, keys, backups, and workspace settings.

## Storage contract

The files and the merge rules do not depend on the storage. The team version is the content that all members pull.

| Operation    | Result                                                                   |
| ------------ | ------------------------------------------------------------------------ |
| `list`       | The path and the revision of each file, and the version of the folder    |
| `read`       | The content of the requested files in one version, with their revisions  |
| `publish`    | Merged, proposed, or outdated                                            |
| `proposal`   | The state of the proposal of the user: none, open, accepted, or rejected |
| `amendments` | What other people changed in the open proposal since the last push       |

- A revision is a text that changes when the content of the file changes. Only the storage knows its meaning.
- Each change in `publish` contains the revision that todai knows, or no revision for a new file.
- `publish` contains all the changes that are not in the team version. Thus, it replaces the content of the open proposal.
- `publish` also contains the versions of the folder and of the proposal that todai read. If one changed, the result can be "outdated".
- A published change is in the team version. A proposed change waits for a merge.
- The storage refuses a change if the team version has a different revision. It never overwrites the work of a teammate.
- A storage without proposals, such as a bucket, publishes immediately. Its `proposal` is always none.
- An error has a type: sign-in necessary, single sign-on necessary, access refused, not found, no connection, or other.

## GitHub storage

| Subject      | Value                                             |
| ------------ | ------------------------------------------------- |
| Location     | Repository on github.com, team branch, and folder |
| Team version | The last commit of the team branch                |
| Sign-in      | The account of the workspace in the GitHub CLI    |
| Revision     | The ID of the blob                                |
| Proposal     | One open pull request for each linked workspace   |

- todai uses the GitHub API with its current client. It needs no `git` program and no clone.
- A pull reads all its files from one commit. Thus, the files are always consistent with each other.
- The team branch is the default branch, unless the user selects a different one.
- todai never commits directly to the team branch.

### Steps of a push

1. todai pulls the team version and merges it with the local data.
2. If a conflict remains, the push stops.
3. todai makes one commit on its own branch, `todai/<login>/<link-id>`.
4. The commit contains the team version and all the local changes that are not merged. It also keeps the changes of reviewers on the branch.
5. If the branch exists, the commit has two parents: the last commit of the branch and the team version.
6. todai opens a pull request, or updates the one that is open.
7. If the user selected "Merge now", todai asks GitHub to merge the pull request.
8. If GitHub refuses the merge because of a conflict, todai starts again from step 1. It tries three times.
9. If the user selected reviewers, todai asks GitHub for their reviews. If GitHub refuses, todai shows the cause.

- With two parents, the branch always moves forward. todai never uses a forced push, and the review comments stay.
- `<link-id>` identifies the link on this computer. Thus, two computers of the same user do not share a branch.
- If GitHub refuses the merge and the team branch did not move, a rule of the repository is the cause. todai does not try again.
- todai sends the ID of the last commit with the merge request. GitHub refuses the merge if the branch changed.
- todai merges with a squash. If the repository does not permit it, todai uses a permitted method.
- todai deletes its branch after the merge.
- Before the merge, todai waits until GitHub knows if it can merge the pull request.
- At the start of a push, todai refuses a public, archived, or renamed repository, and a repository that the user cannot change.
- If the user undid all the changes, todai closes the pull request.

### Commits of reviewers

- Each commit of todai contains the ID of its tree in its message.
- If a person replaces such a commit, the ID is different. todai then looks for its previous commit.
- todai compares the branch with its own last commit. The differences are the changes of the reviewers.
- If a person merged the team branch into the branch, the changes of the team are not changes of the reviewers.
- If a reviewer deletes a file from the branch, the next push adds it again. To refuse a new ticket, the reviewer sets `deletedAt`.

### Two changes to the same ticket

Each change to a ticket also changes the `updatedAt` line. If two pull requests change the same ticket, git finds a conflict.
GitHub then refuses the second merge, and todai merges by field. Git never merges two versions of a ticket without todai.

### Changes in review

A pull does not contain the changes in review of teammates. The user can continue to change the same tickets.

For each file, SQLite also keeps the proposed content. When the team version has the proposed value, todai knows that it comes from the user.
todai then keeps a more recent local value and does not show a conflict.

| State of the pull request | Result                                                              |
| ------------------------- | ------------------------------------------------------------------- |
| Open                      | The changes are "in review". The next push updates the pull request |
| Merged                    | The next pull makes the merged content the new base                 |
| Closed without a merge    | The changes stay local. The user pushes them again or discards them |

### Text of the pull request

- The title contains the number of changed items.
- The description lists the changed items and their changed fields. A reviewer does not need to read the JSON.
- The description does not contain the text of descriptions or notes.
- Titles of tickets are in code format. An invisible character also breaks each mention and each issue reference.
- The code format is not sufficient. GitHub also reads the keywords in commit messages, and a person can merge with this text.
- The commit message contains only the number of changed items and the ID of the tree.

## Pull and push

For each file, SQLite keeps the content and the revision of the last synchronization. This content is the base.

1. Pull lists the team folder and reads only the files with a new revision.
2. If only one side changed since the base, todai keeps that side.
3. If both sides changed, todai merges the fields as shown in the table below.
4. Push does a pull first. If a conflict remains, the push stops until the user resolves it.
5. If the storage refuses a change, todai pulls and merges again.

| Field changed on both sides | Result                                             |
| --------------------------- | -------------------------------------------------- |
| `tagIds`, `links`           | Apply the additions and the removals of both sides |
| `position`                  | Keep the value from the team version               |
| `updatedAt`, `updatedBy`    | Keep the most recent change                        |
| `startedAt`, `completedAt`  | Keep the most recent change of the two sides       |
| A deletion and an edit      | Ask the user                                       |
| The note of a day           | See "Shared notes"                                 |
| All other fields            | Ask the user if the values are different           |

- `id`, `createdAt`, and `createdBy` never change. todai keeps the values from the team version.
- A change of only the `position` is not an edit. The deletion wins, because a move can change the position of other tickets.
- If a side deleted the item and the other side edited it, todai asks only one question: keep it or delete it.
- If both sides deleted the item, todai asks no question.
- A conflict does not change the local value until the user selects a value.
- A conflict stays after a pull. If the team changes the field again, the conflict shows the new value.
- If the two sides become equal, or the team restores the previous value, todai removes the conflict.

### Special files

- An incorrect file keeps its last correct content as the base. todai never overwrites it, and reads it again at each pull.
- If `team.json` is missing, is incorrect, or has a different `id`, todai refuses the pull and the push.
- A member file comes from its owner. If a teammate's file is no longer in the folder, todai removes that member.
- If a person removed the file of an item, todai keeps the item. The next push adds the file again.
- If a person removed the notes file of a teammate, todai removes its copy of these notes.
- A push does not contain a new item that the user already deleted.

## Access

- Each storage uses the sign-in that the user already has. todai does not store passwords or keys for it.
- A linked workspace needs a connected GitHub account, because the login identifies the author. This is true for each storage.
- Each person with access to the team folder can read all its files.
- Each member needs write access to the repository, because todai creates a branch in it. todai does not use forks.
- Only todai enforces the ownership of notes. A team can also use code owners and required reviews on GitHub.
- A note that is no longer shared stays in the history of the repository and of its pull requests.
- A dedicated repository is better. In a code repository, each push can start the workflows of GitHub Actions.

## Implementation

### Modules

| Module                               | Contents                                                  |
| ------------------------------------ | --------------------------------------------------------- |
| `src-tauri/src/team/files.rs`        | The types of the files, their validation, and their paths |
| `src-tauri/src/team/merge.rs`        | The merge by field. It has no database and no network     |
| `src-tauri/src/team/store.rs`        | The conversion between SQLite and the files               |
| `src-tauri/src/team/sync.rs`         | Pull, push, conflicts, and status                         |
| `src-tauri/src/team/records.rs`      | The synchronization data in SQLite                        |
| `src-tauri/src/team/links.rs`        | The links of the workspaces, in the app database          |
| `src-tauri/src/team/storage.rs`      | The storage contract                                      |
| `src-tauri/src/team/contract.rs`     | The tests that each storage must pass                     |
| `src-tauri/src/team/memory.rs`       | The memory storage for tests                              |
| `src-tauri/src/team/summary.rs`      | The changed items and fields of a push, in words          |
| `src-tauri/src/github/repository.rs` | The GitHub storage                                        |
| `src-tauri/src/github/fake.rs`       | The fake GitHub for tests                                 |
| `src-tauri/src/github/real.rs`       | A real repository, for the tests that a person starts     |
| `src-tauri/src/commands/team.rs`     | The commands for the interface                            |
| `src-tauri/src/commands/notes.rs`    | The notes of the user, and those of teammates             |
| `src/lib/domains/planning/`          | Sprints and chantiers                                     |
| `src/lib/domains/team/`              | Team link, push window, conflicts, and status             |

### Detection of local changes

- todai compares each item with its base. It does not use a "changed" flag, because a command can forget to set it.
- A difference only in `updatedAt` or `updatedBy` is not a change.
- `updated_by` is empty in SQLite after a local change. todai writes the login of the link in the file.
- Each command that changes `updated_at` also makes `updated_by` empty. A test reads the commands to make sure of it.

### Merge with a proposal

For each field, the base is the proposed value if the team version has this value. If not, the base is the last synchronized value.
For `tagIds` and `links`, this rule applies to each element. Without it, a tag that the user removed after a push can return.

If the storage tells that the proposal is accepted, the base is the proposed content for all the fields.
A later change of a teammate to the same field is then not a conflict.

A push also merges the changes of reviewers, with the content of the last push as the base. A pull does not read them.

### Safety during a synchronization

- todai does not lock the database during a request. It reads, sends the requests, and then locks the database again.
- After the requests, todai checks the workspace, the link, and the account. If one changed, it drops the result.
- It then merges with the current local data, because the user can edit during the requests.
- Only one synchronization operates at a time.
- The interface saves the open drafts before a pull, as it does before a change of workspace.
- It also saves them before a push, before the solution of a conflict, and before the user discards changes.
- A window stays open during a pull or a push. Thus, the user cannot edit data that the pull changes.
- The number of changes to push comes from the database. The interface reads it again after each change of the data.
- A pull writes all its changes in one transaction. If the pull changes an item, todai makes a backup first.
- todai keeps only the most recent of these backups. Their maximum number is the one for the automatic backups.
- todai also makes a backup before it discards the changes of a closed proposal. It does not delete this backup automatically.

### Synchronization data

- The base, the proposal, and the conflicts are in the workspace database. The link is in the app database.
- The table `sync_state` contains the time of the last pull and the state of the proposal.
- Each has the ID of the link. If the IDs are different, todai ignores the synchronization data.
- Thus, a backup that the user restores has its correct base. The next pull merges it with the team version.
- A workspace that the user creates from a backup is local.

### Team link

- The link contains the location, the team, the username, and the GitHub ID of the user.
- The team in the link must be the team in the folder. If not, todai stops the synchronization.
- The creation of a team opens a pull request with only `team.json` and the member file. The first push adds the tickets.
- To join a team, todai sends all its requests first. It then creates the workspace in one transaction.
- The branch and the pull request belong to one link. Thus, a move or a change of account makes a new link ID.
- They keep the bases. Thus, the local changes do not become conflicts.
- If the old pull request is open, todai shows its address.
- todai asks the GitHub CLI for the token with the username as the CLI writes it. The CLI makes a difference between capitals and lowercase.

### References

SQLite has no foreign key on the sprint, the chantier, and the tags of a ticket. A file can refer to an item that todai does not have.

SQLite also accepts two links with the same address on one ticket, because two teammates can add the same link.
todai refuses the second link only when the user adds it.

The ID of a link is unique in SQLite. If two tickets contain the same link ID, todai treats the second file as incorrect.

### Sprints and chantiers

- The deletion of a sprint or a chantier does not change its tickets. They keep the reference, and todai ignores it.
- The form sends the sprint and the chantier only if the user changed them. The former one can be deleted.
- The lists of choices do not show the sprints that ended and the completed chantiers.
- When a sprint ends, the list of sprints and the page of the sprint show the offer.
- The side panel shows a dot for the last sprint that ended, until the user accepts or refuses the offer.
- The next sprint is the first later sprint that did not end. If there is none, the offer is the backlog.
- A ticket that leaves its sprint keeps its day. Thus, it goes to the backlog only if it has no day.
- If the user refuses the offer, todai keeps the answer on this computer only.

### Shared notes

- The table `notes` contains the notes of the user. The table `team_notes` contains the notes of teammates, which are read-only.
- todai merges the notes of the user by day. A note is different only if its text is different.
- If the user stopped sharing a note on one computer, the note becomes private on the other computer too. todai asks no question.
- The other computer keeps its own text, also if the user edited it there after the last push.
- If two computers have different texts for a shared note, todai asks the user to select one.
- This is also true if the note is private on one computer. Thus, a pull never replaces a private note.
- During this conflict, the user can also stop sharing. The local text then stays private.
- If the user stops sharing all the notes of a month, the file stays in the folder with no notes.
- A note that the user makes empty is deleted. The next push also removes it from the team folder.
- When the user discards a closed proposal, no note is deleted. A new shared note becomes private again.
- When the user creates a team, all the notes become private. Thus, a new team does not receive the notes shared with a former team.
- Before the push, todai tells the user that GitHub keeps the versions of a shared note.
- When the user stops sharing a published note, todai tells the user about older copies and the history of GitHub.
- The calendar shows the notes of teammates, but its search does not find them.
- If the user changes to a different GitHub account, the notes file of the former account stays in the folder.
- todai then shows its notes as those of a teammate. Only the former account can remove them.

### GitHub requests

- todai reads the file list with the REST API, and the contents with GraphQL in groups of 100 files.
- todai uses version 2022-11-28 of the REST API. GitHub supports it until March 2028.
- GitHub recommends its new asynchronous merge. A later change can use it.
- If GitHub truncates the list, todai reads each folder separately.
- todai creates large trees in groups of 200 files. GitHub limits the number of requests that create content.
- todai uses the synchronous merge request. A repository with a merge queue is not supported, and its pull request stays open.

### Checks with the real GitHub

These checks used a private repository of a personal account, in December 2026. One GitHub account had the role of all the members.

- The storage contract passed, without the scenario of the required reviews.
- Two workspaces exchanged their changes, and one of them resolved a conflict.
- GitHub did not make a link from a title that contains a mention or an issue reference.
- The first push of 2,000 tickets took 31 seconds. The first pull took 17 seconds.
- With the fake GitHub, the same push uses 31 requests, and the same pull uses 26 requests.
- The commits of todai are not signed. GitHub signs only the commit of the merge.

These subjects have no check with the real GitHub:

- Required reviews. GitHub permits rules on a private repository only with a paid plan.
- Two different GitHub accounts, and the approval of a teammate.

## Assumptions to confirm

The structure is approved. These three answers are proposals, and the team can still change them.

1. The Notion rules that define a completed page stay local.
2. When a sprint ends, its incomplete tickets stay in it. todai offers to move them to the next sprint.
3. The interface and the files use the word "ticket".

## Local database

- The workspace database gets a new initial schema and a new `application_id`.
- The current databases have version 13. The new schema starts again at version 1.
- With the current `application_id`, todai could later read an old database as a new one.
- The app database keeps its migrations. A new migration adds the link between a workspace and a team folder.
- todai cannot open the current workspaces until the later change transfers their data.
