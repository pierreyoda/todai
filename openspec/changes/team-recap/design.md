# Design: Team Recap

This change uses the tickets of `notion-sprint-tickets`. The rules of that change stay.

## Decisions

The user made the first four decisions. The other decisions are part of this proposal.

| Subject                  | Decision                                                                       |
| ------------------------ | ------------------------------------------------------------------------------ |
| Layouts                  | "By chantier" first, then "By status" and "Grid"                               |
| Tickets                  | One sprint at a time. The page opens on the current sprint                     |
| Dismissed chantiers      | The page shows them last, in smaller cards                                     |
| Selection of the people  | Shared with the team at the next push                                          |
| Changes                  | None. Notion decides who has a ticket                                          |
| Ticket with two people   | It is in the two columns, but the total of the page counts it one time         |
| Ticket without a person  | The column "Nobody", at the end                                                |
| People to select         | The people of the tickets that todai has                                       |
| Person without GitHub    | A person does not need todai or a GitHub account                               |
| Workspace without a team | The page and the selection operate also. todai shares nothing                  |
| Local data               | The people of each ticket, the layout, the filter, and the dismissed chantiers |

## Terms

| Term          | Meaning                                                            |
| ------------- | ------------------------------------------------------------------ |
| Recap person  | A person of Notion that the user selected for the page             |
| Notion ID     | The ID of a person in Notion. It stays the same with a new name    |
| Synced ticket | A ticket with a `notionPageId`, as in `notion-tickets`             |
| Synced sprint | A linked sprint whose switch is on, as in `notion-sprint-tickets`  |
| Own chantier  | A chantier without the mark "From the sprints"                     |
| Team member   | A person with a file in `members/`, known by their GitHub username |

## Selection of the people

The section "People in Team Recap" is on the page "Settings › Team", below the card of the team.
It is there also when the workspace has no team.

- The list shows each person of the synced tickets, with a checkbox, a name, and a number of tickets.
- The number is for the sprint that Team Recap opens on. The text above the list gives its name.
- The people with the most tickets come first. A field searches by name, and ignores accents and uppercase.
- The user of the workspace has the mark "You". todai knows them by the Notion account of the workspace.
- A recap person who has no ticket anymore stays in the list.
- Each change applies immediately. There is no "Save" button.
- The selected people are above the list, in the order of the columns. The user drags them to change this order.
- The keyboard can also move a person: Alt with an arrow key.
- A new person goes to the end.

Two people can have the same name. todai uses only the Notion ID to know them.
A person whose name the token cannot read is not in the list.

### Same person on GitHub

A recap person can be the same person as a team member. todai uses this for two things:

- A regular ticket has only an assignee on GitHub. It goes to the column of the same person.
- The section tells which team members are not in the recap, with the button "Add".

todai finds the same person as follows:

1. The user of the workspace is the same person in Notion and on GitHub.
2. If only one team member and only one person in Notion have a name, they are the same person.
3. The user can select a different team member, or none, in the row of a recap person.

The row of the user has no menu: todai knows who they are.

A team member is the same person as one recap person at most.

## Page

### Sprint

- The page opens on the current sprint. If there is none, it opens on the next one, then on the last ended one.
- The menu contains all the sprints, in the groups of the page of the sprints.
- The page keeps the selected sprint until the user closes the application.
- A synced sprint has the same checks as on its own page, with the same button "Refresh".
- If the sprint has a Notion page but is not synced, the page offers to start its synchronization.
  The button opens the start window of `notion-sprint-tickets`.
- An own sprint shows its regular tickets.
- The button with the number of people opens their selection in the settings.

### Columns

There is one column for each recap person, in the order of the settings.

| Ticket                                                            | Column                                        |
| ----------------------------------------------------------------- | --------------------------------------------- |
| Synced ticket with people in Notion                               | Each recap person among them                  |
| Ticket with an assignee in todai                                  | The same person, if this is a recap person    |
| Synced ticket without a person and without an assignee            | "Nobody"                                      |
| Regular ticket without an assignee, in a workspace with a team    | "Nobody"                                      |
| Regular ticket without an assignee, in a workspace without a team | The user, or "Nobody" if they are not there   |
| Ticket whose people are all out of the recap                      | None. A line below the total gives the number |
| Synced ticket whose people todai does not know                    | None. A message gives the number              |

- One ticket is only one time in a column.
- The column "Nobody" is not there when it has no ticket.
- The top of a column shows the name and the progress. It also gives the number of chantiers and of tickets in progress.
- A person without a ticket in the sprint keeps the column, with the text "Nothing in this sprint".
- The top of the page shows the progress of all the tickets of the columns. It counts each ticket one time.
  It also shows the days that the sprint has left.
- The line "312 tickets of people who aren't here" opens the settings.

"In progress" means that the ticket has a `startedAt` and is not complete, as in the board of a sprint.

### By chantier

Each column has one card for each chantier of the person.

1. The own chantiers. Those with the most tickets in progress come first.
2. The chantiers of the section "From the sprints" that the user did not dismiss, in the same order.
3. The card "No chantier".
4. The dismissed chantiers, below the title "Dismissed chantiers". Each one has one line: its color, its name, and its number.
5. One line for the chantiers whose tickets are all complete: "2 finished chantiers". It opens their cards.
   A dismissed chantier can be there, but not the card "No chantier".

- A card shows the color, the name, and the progress of the chantier. If it is late, the card also shows its due day.
- This progress contains only the tickets of this person in this sprint.
- The bar has the same form as in the list of the chantiers: complete, then in progress with stripes.
- A card shows the first two tickets in progress. "3 more" opens all the incomplete tickets.
  If no ticket is in progress, the text is "Show 3 tickets".
- "Also on it" shows the other recap people with a ticket of this chantier in this sprint.
- A column shows five dismissed chantiers, then "9 more".

### By status

Each column has three groups: "In progress", "To do", and "Done".
Each card shows one ticket with its title and its chantier. A dismissed chantier has a quieter color.
A group shows 10 tickets, then "Show 13 more". The group "Done" is closed at first.

### Grid

The grid has one row for each chantier and one column for each person.

- Each cell shows the progress of this person in this chantier. An empty cell has a dot.
- The rows have the same order as the cards. In each group, the chantiers with the most people come first.
- The dismissed chantiers are closed at first, below the line "Show 40 dismissed chantiers".
- The first column and the first row stay visible when the user scrolls.
- A click on the name of a chantier opens its page.
- The column "Nobody" is the last one, as in the other layouts. It does not count as a person.

### Selection of a chantier

- When the pointer is on a card, the cards of the same chantier stay clear in all the columns. The others fade.
- A click keeps this selection. In "By status", this is a click on the chantier of a ticket. The bar above the columns then shows the name of the chantier and its people.
- This bar has the buttons "Open" and "Clear". Escape also clears the selection.
- The selection stays when the user changes between "By chantier" and "By status".
- The card "No chantier" has no selection.

### Tickets

A click on a ticket opens the window of the ticket. The icon of Notion opens its page in Notion.
The user cannot drag the tickets or the cards.

### Filter and local values

The checkbox "Only in progress" hides the other tickets and the chantiers without a ticket in progress.
The numbers of the page, of the columns, and of the cards do not change.
This computer keeps the layout and the checkbox for all the workspaces.

### Empty page

| Case                                                | Text                                                               | Button           |
| --------------------------------------------------- | ------------------------------------------------------------------ | ---------------- |
| No recap person                                     | Who is in your team?                                               | Choose people    |
| No synced ticket in the workspace                   | The people come from the tickets in Notion. Sync a sprint first    | Open the sprints |
| No sprint                                           | There is no sprint yet                                             | Open the sprints |
| The sprint is not synced                            | The tickets of Sprint 43 aren't synced yet                         | Sync its tickets |
| No connection to Notion, and the people are unknown | Connect this workspace to Notion to see who has each ticket        | Connect Notion   |
| The ticket database has no column for the people    | Your Tickets database has no column that tells who has each ticket | -                |

The first case that agrees is the one that the page shows.

- A sprint with a ticket in a column does not show these cases.
- Without a connection to Notion, the page asks to connect it before it offers to synchronize a sprint.
- The menu of the sprints stays there when a sprint exists and the selection has a person.

## Team files

The selection is in the new file `recap.json`, at the root of the team folder:

```json
{
  "people": [
    {
      "id": "0194a0c0-0000-7000-8000-000000000011",
      "name": "Mona Petit",
      "githubLogin": "mona"
    },
    {
      "id": "0194a0c0-0000-7000-8000-000000000012",
      "name": "Ines Roche",
      "githubLogin": null
    }
  ],
  "createdAt": "2026-12-23T10:00:00Z",
  "updatedAt": "2026-12-23T10:00:00Z",
  "updatedBy": "mona"
}
```

- `id` is the Notion ID. The order of the list is the order of the columns.
- `githubLogin` is the username of the same person on GitHub, in lowercase, or `null`.
- The list has 100 people at most. An ID or a username is there only one time.
- `name` is the last name that todai read in Notion when a person changed the selection.
  A new name in Notion alone makes no change to push.
- The file has no email address and no photo. It does not tell who has a ticket.
- If no member selected a person, there is no file. An empty selection keeps the file, with an empty list.

Why a new file, and not a field of `notion.json`:

- todai refuses a file with an unknown field, and a file without a known one. Some teams already have a `notion.json`.
- An older version of todai ignores an unknown file at the root. Thus, it continues to pull and push.
- The setup of a database is one value with one question. The selection must merge without a question.

The section tells this while the selection has changes to push: "The next push shares these names with your team".
The preview of a push shows the change as "People in Team Recap". The text of the pull request does the same.

### Merge

| Case                                                | Result                               |
| --------------------------------------------------- | ------------------------------------ |
| Each side added different people                    | Keep them all                        |
| One side removed a person that the other one kept   | Remove the person                    |
| Both sides changed the name or the GitHub username  | Keep the most recent change          |
| Both sides changed the order                        | Keep the order of the most recent    |
| Two people get the same `githubLogin` after a merge | Keep it for the first person only    |
| Each side made a first selection                    | Keep all the people of the two sides |

- The merge never asks a question. An error is easy to see and to correct.
- After an order from one side, the people that only the other side has go to the end.
- If only one side changed a value or the order, the merge always keeps this change.
- If the two sides have more than 100 people together, the merge keeps the first 100.
- If the user discards a closed proposal that contains the first selection, the selection becomes empty.

## Local storage

The migration `2026-12-23-02-team_recap/up.sql` contains these changes:

| Table           | Contents                                                                            |
| --------------- | ----------------------------------------------------------------------------------- |
| `recap_people`  | The Notion ID, the name, the GitHub username, and the position of each recap person |
| `recap_state`   | One row with the dates and the author of the file                                   |
| `notion_people` | The Notion ID and the last name of each person of the tickets. Local                |

- Today, a ticket keeps all the IDs of its people, but only five names. The two lists do not always agree.
  Thus, `notion_people` is necessary to give a name to an ID.
- Each check of the tickets writes the names in `notion_people`.
- The migration fills it from the current tickets, if a ticket has the same number of names and IDs.
  Thus, the list is not empty before the next check.
- When the workspace disconnects from Notion, the names stay, as the other values from Notion do.
- A backup contains the three tables.

## Messages

| Case                             | Text                                                   |
| -------------------------------- | ------------------------------------------------------ |
| Subtitle of the page             | Who works on what, from the tickets in Notion          |
| People out of the recap          | 312 tickets of people who aren't here                  |
| Unknown people                   | todai doesn't know yet who has 3 of the tickets        |
| Team member out of the recap     | Tom Weber is in your GitHub team, but not in the recap |
| Before the push                  | The next push shares these names with your team        |
| Person without a ticket          | Nothing in this sprint                                 |
| "Only in progress", empty column | Nothing in progress                                    |

## Implementation

| Module                                     | Contents                                                 |
| ------------------------------------------ | -------------------------------------------------------- |
| `src-tauri/src/commands/recap.rs`          | The people, their selection, and the tickets of the page |
| `src-tauri/src/commands/synced_tickets.rs` | The names of the people at each check                    |
| `src-tauri/src/team/files.rs`              | The file `recap.json` and its validation                 |
| `src-tauri/src/team/merge.rs`              | The rule for the list of people                          |
| `src-tauri/src/team/store.rs`              | The read and the write of the selection                  |
| `src/lib/domains/recap/`                   | The new domain: the page, its layouts, and the section   |
| `src/routes/(workspace)/recap/`            | The route of the page                                    |
| `src/routes/settings/team/`                | The section, below the settings of the team              |
| `src/lib/shell/SidePanel.svelte`           | The new link                                             |

- The domain `recap` uses `workspaces`, `team`, `planning`, and `tickets`. No domain uses `recap`.
- One command gives the tickets of the sprint with only the values that the page needs. It does not give the descriptions.
- Pure functions in `model/` calculate the columns, the cards, and the grid. The tests use them without a screen.
- The page uses the current components for the progress bar, the window of a ticket, and the start window.

## Alternatives

- **All the open tickets of each person.** Refused by the user. The columns become too long.
- **Hide the dismissed chantiers.** Refused by the user. They can have half of the tickets of a sprint.
- **A selection for each computer.** Refused by the user. Each teammate would do the same work.
- **Only the team members on GitHub.** Some people of the team do not have a GitHub account.
- **The full list of the users of the Notion workspace.** It needs one more permission of the token.
  It also contains guests and people of other teams.
- **A drag from one column to a different one.** todai does not write to Notion. The next check would cancel the change.
- **The number of tickets as a score.** The page shows the work in progress. It does not compare the people.

## Assumptions to confirm

- The ticket database of the user has a column for the people. The current workspace confirms it.
- A page with 1,000 tickets and 30 people opens in less than 0.5 seconds. Step 7 measured 0.43 seconds at most in WebKit.
- An older version of todai ignores `recap.json`. Step 0 of `tasks.md` tests it.
