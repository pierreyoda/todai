# Design: sprints from Notion

## Decisions

The user accepted the first six decisions. The other decisions are part of this proposal.

| Subject             | Decision                                                                                |
| ------------------- | --------------------------------------------------------------------------------------- |
| Which sprints       | The current sprint and the next three. The user does not select them                    |
| Name and days       | Notion decides. They are read-only in todai. The goal stays in todai                    |
| Setup               | todai finds the database through the relations of the chantiers. The user confirms once |
| More than one       | A ticket can have more than one sprint in Notion. todai uses one of them                |
| Different sprint    | todai offers to move the tickets as a group. Nothing moves before the user accepts      |
| Existing sprints    | A todai sprint with the same days becomes the Notion sprint                             |
| Direction           | Read only. todai never writes to Notion                                                 |
| Own sprints         | The user can still create, change, and delete them                                      |
| Shared data         | The setup, the page, the name, and the days                                             |
| Local data          | The times of the checks, the pages that are gone, and the refused moves                 |
| Pages that are gone | todai deletes the sprint if nobody used it. If not, the user decides                    |

A linked sprint is a sprint with a `notionPageId`. An own sprint has none.

## Setup

A button on the page of the sprints opens a window. The user does this one time for each workspace.

| Value        | Suggestion                                                                            |
| ------------ | ------------------------------------------------------------------------------------- |
| Database     | A relation of the chantiers, or of the tickets, whose name or database says "sprint"  |
| Start column | A date column with a usual name, for example "Start". If none, the first date column  |
| End column   | A date column with a usual name, for example "End". If none, the end of the start one |

- One date column is sufficient if its values have a start and an end.
- If no relation has a usual name, todai suggests nothing. The user selects one of the related databases with a date column.
- The window shows the sprints that arrive, and which sprints of todai become one of them.
- The user can change the columns. The window then shows the result again.
- The window tells that the next push shares the setup and the sprints, if the workspace has a team.
- Without a chantier database, the window tells to set it first, because its relations lead to the sprints.

## Sprints that arrive

Each check reads all the pages of the sprint database. A page is a sprint if it has a start day and an end day.

1. todai updates the name and the days of each linked sprint.
2. It links each own sprint that has the same days as a page without a sprint.
3. It creates the current sprints and the next three sprints, if they do not exist.

- "Current" and "next" use the date of the computer.
- The end day is part of the sprint, as in todai.
- A time in a date has no effect. todai uses the day.
- If two own sprints have the same days as a page, todai links the oldest one.
- A linked own sprint keeps its ID, its goal, and its tickets. It gets the name from Notion.
- If a page has no title, the sprint keeps its last name, or gets the name "Untitled".
- If the days of a page are missing or reversed, its sprint keeps its last days.
- todai does not create the sprints that ended before the setup.

### Sprints that ended

A linked sprint stays after its end, because its tickets tell what occurred.
"Ended" does not show a linked sprint without a ticket and without a goal. todai does not delete it.

## Read-only values

| Value                    | Linked sprint            |
| ------------------------ | ------------------------ |
| Name, first day, end day | Notion                   |
| Goal                     | todai                    |
| Tickets                  | todai, with the offers   |
| Deletion                 | Only if its page is gone |

todai also refuses these changes in the Rust commands, not only in the screens.

## Checks

| Occasion                                    | Condition                                 |
| ------------------------------------------- | ----------------------------------------- |
| The user opens a page of the sprints        | The last check is more than 5 minutes old |
| The application is open on a different page | The last check is more than one day old   |
| "Refresh", or a new setup                   | None                                      |

- A check needs one request for the columns, and one request for each 100 pages.
- If the user synchronizes the tickets of a chantier, a check needs two more requests.
  They read the columns of the tickets, then the tickets of the user.
  Only the tickets in the current sprint and in the next three are necessary.
- These requests update the tickets that todai already has. They create no ticket.
- If these requests fail, todai keeps the result for the sprints. The page of the sprints shows the problem.
- The checks use the same queue as the chantiers and the links.
- If a check does not read all the pages, todai creates and removes nothing.
- If the start or the end column does not exist anymore, the sprints do not change. The page shows a message.

### Page that a check does not return

The page is in the trash, or in a different database.

| Sprint                                             | Result                                       |
| -------------------------------------------------- | -------------------------------------------- |
| todai created it, and it has no ticket and no goal | todai deletes it                             |
| Each other linked sprint                           | It stays, and its page shows a message       |
| The page returns                                   | The sprint returns, or the message goes away |

The message has two buttons: "Keep it as your own" removes the link, and "Delete the sprint" keeps its tickets.

## Offer to move tickets

A check of a ticket in Notion already gives the pages that it is related to. The sprints are among them.

### Sprint of a ticket

todai uses one sprint of Notion for a ticket. It looks only at the linked sprints that todai has:

1. The current sprint, if the ticket is in it.
2. If not, the next sprint that the ticket is in.
3. If all its sprints ended, there is no offer.

todai offers to move a ticket to this sprint when all these conditions are true:

- The ticket is incomplete.
- It is a regular ticket with a link to its page, or a synced ticket of the user.
- In todai, the ticket is not in one of its Notion sprints that is current or next.
- The user did not refuse this sprint for this ticket.

Thus, a ticket that the user moved to the next sprint stays there, if Notion only knows the old one.

### Screens of the offer

| Screen              | Offer                                                             |
| ------------------- | ----------------------------------------------------------------- |
| Page of the sprints | One line for each sprint: "12 tickets are in Sprint 43 in Notion" |
| Page of a sprint    | The line of this sprint                                           |

- "Move them" moves all the tickets, with "Undo".
- "Choose" shows the tickets, and where each one is now. todai does not offer the others again for this sprint.
- "Leave them" refuses all of them.
- A moved ticket keeps its day, its chantier, and its order.

### End of a sprint

The page of the sprints already offers to move the incomplete tickets of the sprint that ended.
If some of them are in the next sprint in Notion, the message tells how many.
It also gets a button to move only these tickets.
The line of the next sprint does not count them again.
"Leave them" also refuses the move of these tickets to the next sprint.

## Stop

"Stop using" in the setup window removes the link of all the sprints.

- todai deletes the sprints that it created and that nobody used. The others become own sprints.
- A different chantier database, or none, also stops the use of the sprint database.
- When the user starts again, the sprints with the same days get their link again.
- If Notion is not connected, the sprints keep their last values.

## Team files

`notion.json` gets the field `sprints`. It is `null` before the setup.
`endColumn` is `null` if the start column contains the two days.

```json
{
  "sprints": {
    "dataSourceId": "3c5d8e21-7a4b-4c19-9e06-1f2a3b4c5d6e",
    "title": "Sprints",
    "startColumn": { "id": "sT%3Aa", "name": "Start" },
    "endColumn": { "id": "eN%3Fd", "name": "End" }
  }
}
```

The file of a sprint gets `notionPageId`:

```json
{
  "notionPageId": "5e1f0a9c3b7d42868c1e9f0b2a4d6c8e"
}
```

- The ID of a sprint that todai creates comes from its page, as for a chantier. `createdAt` is the creation time of the page.
- Thus, two members get the same sprint before they push.
- A teammate without a Notion connection sees the sprints of the last push.

### Merge

| Case                                                       | Result                         |
| ---------------------------------------------------------- | ------------------------------ |
| Both sides changed the name or the days of a linked sprint | Keep the most recent change    |
| Both sides changed the name or the days of an own sprint   | Ask, as before                 |
| Both sides changed the goal                                | Ask, as before                 |
| Both sides changed the setup of the sprint database        | Ask one question for the setup |

### Duplicates

Two sprints can have the same page. This occurs if one member links an own sprint and a different member gets a new one.
After a pull, todai keeps only one of them, in the same transaction.

1. todai keeps the sprint with the oldest `createdAt`. If the times are equal, it keeps the one with the smaller ID.
2. The tickets of the other sprint move to it.
3. An empty goal gets the goal of the other sprint. If the two goals are different, todai adds the other one after it.
4. It deletes the other sprint.

## Local storage

The migration `2026-12-22_07-notion_sprints/up.sql` contains these changes. The older migrations do not change.

| Table                 | Contents                                                               |
| --------------------- | ---------------------------------------------------------------------- |
| `sprints`             | New column `notion_page_id`, with an index                             |
| `notion_database`     | New column `sprints`: this field of `notion.json`                      |
| `notion_sprint_state` | The time of the last check, its setup, and if its columns exist. Local |
| `gone_sprint_pages`   | The pages that the last check did not find. Local                      |
| `sprint_refusals`     | The tickets that the user refused to move, by page of a sprint. Local  |
| `ticket_sprint_pages` | View: the linked sprints that each incomplete ticket is in, in Notion  |

## Messages

| Case                                      | Text                                                                 |
| ----------------------------------------- | -------------------------------------------------------------------- |
| No chantier database                      | Set the Notion database of your chantiers first                      |
| No related database with a date           | Neither your chantiers nor their tickets are related to sprints      |
| No sprint now or later                    | This database has no current or upcoming sprint                      |
| A selected column does not exist anymore  | The dates of the sprints can't be read: select their columns again   |
| The token cannot read the sprint database | This workspace's Notion token can't read the database of the sprints |
| The page of a sprint is gone              | Its page isn't available in Notion anymore                           |
| Name and days in the edit window          | Its name and its days come from Notion                               |

## Implementation

| Module                                    | Contents                                                    |
| ----------------------------------------- | ----------------------------------------------------------- |
| `src-tauri/src/notion/sprints.rs`         | The values of a sprint from a page. It has no database      |
| `src-tauri/src/notion/setup.rs`           | The suggestions for the database and its columns            |
| `src-tauri/src/notion/client.rs`          | The query of the sprints, and of the tickets of the user    |
| `src-tauri/src/commands/sprints.rs`       | The setup, the changes of the sprints, and the checks       |
| `src-tauri/src/commands/sprint_offers.rs` | The offers and the refusals                                 |
| `src-tauri/src/commands/planning.rs`      | The refused changes                                         |
| `src-tauri/src/team/`                     | The new fields, their merge, and the duplicates             |
| `src/lib/domains/planning/`               | The setup window, the Notion line, and the read-only values |
| `src/lib/domains/tickets/`                | The offers                                                  |

## Alternatives

- **Select each sprint.** All the sprints are useful at their time. A selection would be a task for each new sprint.
- **Create all the sprints.** A database can contain sprints for more than a year. The lists would become too long.
- **Move the tickets without a question.** The user can have a different plan in todai. Many tickets have more than one sprint.
- **Several sprints for a ticket.** The progress of a sprint would count a ticket more than one time.
- **Read the tickets from the page of a sprint.** Notion returns only the first 25 tickets of a relation.
- **Search all the databases of Notion.** The relations are sufficient, and the user has nothing to type.

## Assumptions to confirm

- No team uses the team files yet. If a team uses them, this change needs `formatVersion` 2.
- One sprint database is sufficient for a workspace, and its sprints follow each other.
