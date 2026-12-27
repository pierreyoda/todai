# Specification workflow

This file explains the life of a specification, from the proposal to the archive.
For the format and the writing rules, read [README.md](README.md).

## The main rule

**On `main`, each folder in `openspec/changes/` is approved.** The file `tasks.md` tells if there is work to do.
The folder `archive/` contains the changes that are complete.

## States

The place of a specification and its tasks give its state.

| State       | Where                                                                  | Meaning                                                     |
| ----------- | ---------------------------------------------------------------------- | ----------------------------------------------------------- |
| Proposal    | In an open pull request that is ready for review                       | The team discusses it. Do not start the code.               |
| Approved    | In a pull request with an approval from another person                 | The team accepts this version. Merge the pull request.      |
| Ready       | In `openspec/changes/<change>/` on `main`, with no task done           | A developer can start the code.                             |
| In progress | The same folder, with some tasks done                                  | A developer works on it. Ask before you start another task. |
| Developed   | The same folder, with only the checks by a person or the archive to do | The code is on `main`. The folder waits for the release.    |
| Complete    | In `openspec/changes/archive/` on `main`                               | The feature is released. `openspec/specs/` contains it.     |
| Rejected    | In a closed pull request, without a merge                              | The team does not want this change.                         |

## Pull requests: draft, ready, assignee, and reviewer

This rule applies to all pull requests, not only to the specifications.

1. Open each pull request as a draft. This applies to people and to AI agents.
2. "Ready for review" means that a reviewer can review the pull request now. An incomplete pull request must not have this status.
3. Before you mark a pull request as ready, check these points:
   - The work is complete.
   - The description is correct.
   - The local checks pass.
   - No known problem is hidden.
4. If a review or a check shows that much work remains, convert the pull request back to a draft.

Use these commands:

```bash
gh pr create --draft --assignee @me
gh pr edit --add-reviewer <login>
gh pr ready
gh pr ready --undo
```

Replace `<login>` with the login of the reviewer. If an AI agent opens the pull request, replace `@me` with the login of the person who asked for the work.

### Assignee and reviewer

1. Each open pull request has an assignee: the person who does the work. By default, the assignee is its creator.
2. Each pull request that is ready for review has a reviewer: the most suitable person. By default, the reviewer is the other member of the repository.
3. If an AI agent opens the pull request, the assignee is the person who asked for the work.
4. The reviewer is not the creator, and not the last person who pushes a commit. For a change of `openspec/`, the reviewer is a code owner. The file `.github/CODEOWNERS` lists them. See [Approval](#approval).

> "Always open the PRs as drafts. Since most of our PRs come from agents, that covers almost everything."
> — Claude, the LLM of a maintainer, about its own colleagues

## Approval

The proposal is a pull request that contains only the specification files.
The approval of the pull request is the approval of the specification.

These rules apply to each pull request that changes `openspec/`:

1. The pull request has a minimum of one approval.
2. The approval comes from a code owner of `openspec/`. The file `.github/CODEOWNERS` contains the list.
3. The creator of the pull request cannot approve it.
4. The last person who pushes a commit cannot approve it.
5. The approval applies to one version. If a new commit changes the content, ask for a new approval.
6. The author answers the open questions before the merge. A ready specification has no open question that stops the work.

There are two code owners today. If a code owner pushes a commit to the pull request of the other one, nobody can approve it.
Write a review comment instead. The creator then pushes the correction.

### Repository settings

GitHub does not apply these rules yet. Until then, the team applies them manually.
The owner of the repository adds a rule for the branch `main` with these settings:

| Setting in GitHub                                                | Value | Rule |
| ---------------------------------------------------------------- | ----- | ---- |
| Require a pull request before merging                            | On    | 1    |
| Required approvals                                               | 1     | 1    |
| Require review from Code Owners                                  | On    | 2    |
| Dismiss stale pull request approvals when new commits are pushed | On    | 5    |
| Require approval of the most recent reviewable push              | On    | 4    |

GitHub always applies rule 3. The author and the reviewer check rule 6.

- These settings apply to all the pull requests to `main`, not only to `openspec/`.
  Only the review from the code owners is limited to `openspec/`.
- The repository is public. Thus, these settings need no paid plan.

## Development

1. Select a folder in the state "Ready".
2. Create a branch for the code, for example `feat/<change>`.
3. Do the tasks of `tasks.md`. Use one or more pull requests.
4. Mark each task in the pull request that completes it.
5. Give the path of the specification in the description of each pull request.

## Change of an approved specification

If the code shows that the specification is incorrect, do not silently make a different feature.

1. Open a pull request that changes the specification.
2. Get a new approval.
3. Continue the code that depends on this change.

A spelling correction does not need a separate pull request.

## End of a change

After the release, one pull request does these two operations:

1. Merge the delta specifications into `openspec/specs/`.
2. Move the folder of the change to `openspec/changes/archive/`.

If the team cancels a ready change, remove its folder with a pull request that explains the reason.
