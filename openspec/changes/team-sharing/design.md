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
- The statuses of the GitHub and Notion links.
- The Notion rules that define a completed page.
- The settings of the storage, such as the repository, the branch, and the folder.
- The pull request that is open, and the content that it proposes.
- Tokens, keys, backups, and workspace settings.

## Storage contract

The files and the merge rules do not depend on the storage. The team version is the content that all members pull.

| Operation  | Result                                                                   |
| ---------- | ------------------------------------------------------------------------ |
| `list`     | The path and the revision of each file in the team version               |
| `read`     | The content of the requested files, with their revisions                 |
| `publish`  | Published, proposed, or refused                                          |
| `proposal` | The state of the proposal of the user: none, open, accepted, or rejected |

- A revision is a text that changes when the content of the file changes. Only the storage knows its meaning.
- Each change in `publish` contains the revision that todai knows, or no revision for a new file.
- A published change is in the team version. A proposed change waits for a merge.
- The storage refuses a change if the team version has a different revision. It never overwrites the work of a teammate.
- A storage without proposals, such as a bucket, publishes immediately. Its `proposal` is always none.
- An error has a type: sign-in necessary, access refused, not found, no connection, or other.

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

- With two parents, the branch always moves forward. todai never uses a forced push, and the review comments stay.
- `<link-id>` identifies the link on this computer. Thus, two computers of the same user do not share a branch.
- If GitHub refuses the merge and the team branch did not move, a rule of the repository is the cause. todai does not try again.
- todai sends the ID of the last commit with the merge request. GitHub refuses the merge if the branch changed.
- todai merges with a squash. If the repository does not permit it, todai uses a permitted method.
- todai deletes its branch after the merge.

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
- The commit message contains only the number of changed items.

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
| All other fields            | Ask the user if the values are different           |

- `id`, `createdAt`, and `createdBy` never change. todai keeps the values from the team version.
- A change of only the `position` is not an edit. The deletion wins, because a move can change the position of other tickets.
- If a side deleted the item and the other side edited it, todai asks only one question: keep it or delete it.
- If both sides deleted the item, todai asks no question.
- A conflict does not change the local value until the user selects a value.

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
| `src-tauri/src/team/storage.rs`      | The storage contract, and the memory storage for tests    |
| `src-tauri/src/github/repository.rs` | The GitHub storage                                        |
| `src-tauri/src/commands/team.rs`     | The commands for the interface                            |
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

### Safety during a synchronization

- todai does not lock the database during a request. It reads, sends the requests, and then locks the database again.
- After the requests, todai checks the workspace, the link, and the account. If one changed, it drops the result.
- It then merges with the current local data, because the user can edit during the requests.
- Only one synchronization operates at a time.
- The interface saves the open drafts before a pull, as it does before a change of workspace.

### Synchronization data

- The base, the proposal, and the conflicts are in the workspace database. The link is in the app database.
- Each has the ID of the link. If the IDs are different, todai ignores the synchronization data.
- Thus, a backup that the user restores has its correct base. The next pull merges it with the team version.
- A workspace that the user creates from a backup is local.

### References

SQLite has no foreign key on the sprint, the chantier, and the tags of a ticket. A file can refer to an item that todai does not have.

SQLite also accepts two links with the same address on one ticket, because two teammates can add the same link.
todai refuses the second link only when the user adds it.

The ID of a link is unique in SQLite. If two tickets contain the same link ID, todai treats the second file as incorrect.

### GitHub requests

- todai reads the file list with the REST API, and the contents with GraphQL in groups.
- If GitHub truncates the list, todai reads each folder separately.
- todai creates large trees in groups of 200 files. GitHub limits the number of requests that create content.
- todai uses the synchronous merge request. A repository with a merge queue is not supported, and its pull request stays open.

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
