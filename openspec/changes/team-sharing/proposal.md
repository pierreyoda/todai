# Share a workspace with a team

Status: in review. The JSON structure is approved. See `design.md`.

## Why

A team wants to share its tickets in todai. The team does not want to operate a backend or a database.

## What changes

- A workspace is local, or it is linked to one team folder in a storage.
- The first storage is a private GitHub repository. No other git host is supported.
- Each push to GitHub goes through a pull request. At each push, the user merges it immediately or requests a review.
- A later change can add a storage, such as an Amazon S3 bucket. It does not change the files or the merge rules.
- The user starts each pull and each push manually. SQLite stays the local storage.
- A ticket has an optional day, an optional sprint, an optional chantier, and an optional assignee.
- A note stays local until its author shares it.
- The current SQLite migrations are replaced by a new initial schema.

## Impact

- todai cannot open the current workspaces until a later change transfers their data.
- todai does not change or delete the files of these workspaces.

## Capabilities

- `ticket-planning`: days, sprints, chantiers, assignees, and order.
- `team-link`: the link between a workspace and a team folder.
- `team-files`: the files in the team folder.
- `team-storage`: the contract that each storage obeys.
- `github-storage`: the GitHub repository and its pull requests.
- `team-sync`: pull, push, and conflicts.
- `shared-notes`: the notes that an author shares.
- `workspace-storage`: the new local schema.

## Out of scope

- The transfer of data from the current workspaces. This is a later change.
- Automatic synchronization.
- The encryption of the files in the team folder by todai.
- Amazon S3 and all other storages. Amazon S3 is a later change.
- Git hosts other than github.com.
