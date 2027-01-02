# Design: tickets of a chantier from Notion

## Decisions

The user made the first four decisions. The other decisions are part of this proposal.

| Subject          | Decision                                                                                 |
| ---------------- | ---------------------------------------------------------------------------------------- |
| Which chantiers  | The user starts the synchronization for each chantier                                    |
| Completion       | Only Notion completes a synced ticket                                                    |
| Finished tickets | They arrive too, as completed tickets                                                    |
| Backlog          | It shows only the synced tickets of the user                                             |
| Direction        | Read only. todai never writes to Notion                                                  |
| "Doing"          | Notion decides, as for the completion                                                    |
| Weight           | Notion decides, if the page has a weight                                                 |
| Assignee         | todai shows the people from Notion. The assignee in todai stays a different value        |
| Pull requests    | A synced ticket gets a link to each GitHub pull request of its page                      |
| Shared data      | The switch, the setup, the page, the title, the progress, the weight, and the links      |
| Local data       | The status, the people, the order of the statuses, and the times of the checks           |
| Removed pages    | todai deletes the ticket if nobody used it. If not, the ticket stays as a regular ticket |

A synced ticket is a ticket with a `notionPageId`. A regular ticket has none, even if it has a link to a Notion page.

## Origin of each value

| Value                       | Synced ticket                                               |
| --------------------------- | ----------------------------------------------------------- |
| Title                       | Notion                                                      |
| Completion                  | Notion, from the finished statuses                          |
| "Doing"                     | Notion, from the "In progress" group of its Status column   |
| Estimate                    | Notion, in points, if the page has a weight. If not, todai  |
| Status, people, unique ID   | Notion                                                      |
| Chantier                    | Notion                                                      |
| Day, sprint, order, urgent  | todai                                                       |
| Description, tags, assignee | todai                                                       |
| Links to pull requests      | Notion, from the pull request column                        |
| Other links                 | todai. The user cannot remove a link that comes from Notion |

- If the status column is a select column, it has no groups. The user then decides "Doing" in todai.
- A weight is a number, or an option whose name is a number. It must be a whole number from 1 to 100.
- todai ignores each other weight. The user can then set the estimate.
- An untitled page keeps its last title, or gets the title "Untitled".

## Setup of the ticket database

The user does this setup one time for each workspace, when the user starts the first synchronization.
todai suggests each value. In most cases, the user only confirms.

| Value             | Suggestion                                                                          |
| ----------------- | ----------------------------------------------------------------------------------- |
| Relation          | A relation of the chantiers to a database whose own relation is its other side      |
| Status column     | The Status column                                                                   |
| Finished statuses | The "Done when" rule of this database. If it has none, the "Complete" group         |
| People column     | A people column with a usual name, for example "Assignee". If none, the first one   |
| Weight column     | A number or select column with a usual name, for example "Points". If none, nothing |
| Pull requests     | A relation with a usual name, for example "Pull Requests". If none, nothing         |

- A ticket database can have more than one relation to the chantiers. The two sides of a relation tell which one is correct.
- If the relation has only one side, the user selects the column.
- The people column is necessary to know the tickets of the user. Without it, the backlog shows only those assigned in todai.
- The finished statuses also apply to the ticket links to this database, as for the chantiers.

## Pull requests

The GitHub integration of Notion keeps the pull requests in a database. A relation connects them to the tickets.
Each page of this database contains the address of its pull request on GitHub.

1. todai reads the pages of the tickets. Each one gives the IDs of its first 25 pull requests.
2. For the IDs that todai does not know, it queries the database of the pull requests.
3. The query filters on the other side of the relation, for a maximum of 100 tickets at a time.
4. todai keeps the address of each pull request. This address never changes, so todai asks only one time.
5. The synced ticket gets a link to each address. If it already has this link, nothing changes.

- The links then show their status from GitHub, as all the links to pull requests.
- If the page on the screen shows a new link, todai asks GitHub for its status immediately. It does not wait for the next links check.
- todai does this also when the links check is off in the settings, as for a link that the user adds.
- If a pull request leaves the page in Notion, todai removes its link. It keeps the links that the user added.
- The ID of the link comes from the page of the ticket and from the address of the pull request.
- Thus, two members get the same link, and todai knows which links come from Notion.
- If the token cannot read a pull request, the ticket has no link for it. The next full check asks again.
- If the relation has only one side, todai does not offer it as the pull request column.
- When the synchronization stops, the links stay on the tickets that stay.

## Start of the synchronization

The switch opens a window. todai reads all the tickets of the chantier before it shows this window.

1. The window shows the number of tickets, and how many of them are finished.
2. It shows the regular tickets with a link to one of these pages. The user selects those to sync.
3. For these tickets, it tells which titles change and which completed tickets become incomplete.
4. It tells that the next push shares the titles with the team, if the workspace has a team.
5. The user confirms. todai writes all the tickets in one transaction.

- If two regular tickets have a link to the same page, the user selects one at most.
- If the user does not select a regular ticket, it does not change. todai then creates a new ticket for the page.
- A selected ticket keeps its ID, its day, its sprint, its description, and its tags.
- A new ticket goes after all the other tickets. The new tickets are in the order of their creation in Notion.
- `createdAt` is the creation time of the page. A finished ticket gets the time of the last change as `completedAt`.

## Stop of the synchronization

- When the user stops it, todai deletes the synced tickets that nobody used. The other tickets become regular tickets.
- The window shows the two numbers before the user confirms.
- When the user starts it again, the deleted tickets return.
- The removal of a chantier, of its link, or of the database also stops the synchronization.
- If the user selects a different ticket database, all the synchronizations stop.

Nobody used a ticket when all these conditions are true:

- todai created it from its page. A ticket that the user created stays.
- It has no day, no sprint, no description, no tag, and no assignee.
- It is not urgent, and all its links come from Notion.
- Its estimate comes from Notion, or is empty.

## Tickets that a person deleted

A deleted ticket stays in the database, as before. Its `notionPageId` tells who deleted it.

| Deleted by          | `notionPageId` | Next check                                      |
| ------------------- | -------------- | ----------------------------------------------- |
| The user            | It stays       | todai does not create the ticket again          |
| The synchronization | `null`         | If the page returns, todai restores this ticket |

The page of the chantier shows the number of tickets that the user deleted, with a button to restore them.

## Checks

| Check | When                                                             | Contents                                                |
| ----- | ---------------------------------------------------------------- | ------------------------------------------------------- |
| Quick | The user opens the page of the chantier, and then each 5 minutes | The tickets of the chantier that changed                |
| Full  | "Refresh", a new setup, or a last full check that is one day old | All its tickets, then each synced ticket not returned   |
| Links | A different screen shows a synced ticket, as for all the links   | The page of each ticket. A finished one: one time a day |

- The query filters on the relation. The list inside the page of the chantier has only the first 25 tickets.
- When the last check is less than 5 minutes old, the opening of the page does no check.
- A quick check filters also on `last_edited_time`, and starts one minute earlier, as for the chantiers.
- A quick check also renews the time of the tickets that did not change. Thus, todai does not ask for each page.
- A quick check cannot see that a ticket left the chantier. The links check or the full check sees it.
- Each read of a page changes its synced ticket, for all three checks. Thus, the calendar and the sprints are correct too.
- If a full check stops before the end, todai keeps the pages that it read. It removes no ticket.
- The next check is then a full check again.
- A chantier with 1,000 tickets needs 10 requests for a full check. A chantier with 100 tickets or less needs 1 request.
- New pull requests need one more request for each 100 pull requests. Without a new one, there is no request.
- The checks use the same queue as the chantiers and the links.

### Page that a check does not return

todai asks for the page itself, and then decides:

| Answer of Notion                          | Result                                                              |
| ----------------------------------------- | ------------------------------------------------------------------- |
| The page still belongs to the chantier    | No change                                                           |
| It belongs to a different synced chantier | The ticket moves to this chantier                                   |
| It belongs to no synced chantier          | todai deletes the ticket if nobody used it. If not, it is regular   |
| The page is in the trash                  | The same                                                            |
| No access, or the page does not exist     | The ticket stays with its last values. The chantier shows a message |

- A ticket that becomes regular leaves the chantier, and keeps its link to the page.
- If the page has more than 25 chantiers, Notion does not return them all. todai then makes no change.

### Ticket in more than one chantier

A ticket has one chantier in todai. In Notion, a ticket can have more.

- The ticket stays in its chantier while the page belongs to it in Notion.
- If the ticket is new, it goes to the first of its synced chantiers, in the order of Notion.
- The other chantier shows "1 ticket is in another chantier", with a link.

## Screens

| Screen                    | Change                                                                              |
| ------------------------- | ----------------------------------------------------------------------------------- |
| Page of a linked chantier | The switch, the time of the last check, "Refresh", and the messages                 |
| Row of a synced ticket    | The status from Notion and the people. The checkbox is closed, with the cause       |
| Board                     | A synced ticket does not move to another column. Its order and "Urgent" can change  |
| Page of a chantier        | A button with only an icon on each synced ticket, "Open in Notion", before its menu |
| Edit window               | The title, the status, and the chantier are read-only, with "Open in Notion"        |
| Menu of a ticket          | No change of the chantier, or of the weight if it comes from Notion                 |
| Backlog                   | Only the synced tickets of the user                                                 |
| Settings, integrations    | The setup of the ticket database, and the new text about the completion             |

- A ticket is of the user if the people column contains the connected Notion user. The assignee in todai also counts.
- A teammate without a Notion connection has no people. For this teammate, only the assignee in todai counts.
- The list and the "Done" column show 50 finished tickets, then 50 more with "Show more".
  A page with about 1,000 tickets then opens in 0.2 seconds, and not in 7 seconds.
- "Mark as done" does not appear for a synced ticket, because the ticket is then already complete.
- todai also refuses these changes in the Rust commands, not only in the screens.
- A teammate can add a synced ticket that Notion did not yet tell about on this computer.
  For this ticket, todai also refuses a change of "Doing" and of an estimate in points.

## Sort of the tickets

The page of a chantier sorts its tickets in the order of the user, by title, or by status.
The choice is the same for all the chantiers, and stays on this computer.

- All the synced chantiers have the same ticket database. Thus, one window sets the statuses for the full workspace.
- In this window, the user changes the order of the statuses, and hides some of them.
- One checkbox shows or hides all the statuses. It shows them all when only some of them are visible.
- Until the user changes them, they follow the order of Notion. A new status comes after the one that it follows there.
- A hidden status has an effect only on the sort by status. The page then shows the number of hidden tickets.
- The tickets without a status from Notion come last, in the order of the columns of the board.
- The finished tickets stay after the other tickets, for each sort.
- Each check of the tickets also reads the statuses. It makes no more requests than before.
- When Notion gives a new name to a status, the next check of each chantier reads all its tickets again.
- The statuses and their order are local. The team files do not contain them.

## Team files

`notion.json` gets the field `tickets`. It is `null` before the first synchronization.

```json
{
  "tickets": {
    "dataSourceId": "7e2b9c40-5d1a-4f6e-8b3c-2a9d0e4f7c11",
    "title": "Tickets",
    "chantierColumn": { "id": "rL%3Dt", "name": "Chantiers" },
    "statusColumn": { "id": "sT%40u", "name": "Status" },
    "peopleColumn": { "id": "pE7o", "name": "Assignee" },
    "weightColumn": { "id": "wG%3Et", "name": "Points" },
    "pullRequestColumn": { "id": "pR%40q", "name": "Pull Requests" },
    "finishedOptions": [{ "id": "d0n3", "name": "Released" }]
  }
}
```

The file of a chantier gets `syncTickets`, and the file of a ticket gets `notionPageId`:

```json
{
  "syncTickets": true,
  "notionPageId": "0b7c1f7a2f0e4a579d6c3f1f0c5a9e33"
}
```

- `syncTickets` can be `true` only if the chantier has a page.
- The ID of a new synced ticket comes from its page, as for a chantier. The ID of its link comes from the page too.
- Thus, two members who synchronize the same chantier get the same tickets and the same links.
- A change of a status that changes only the local values is not a change to push.

### Merge

| Case                                                          | Result                         |
| ------------------------------------------------------------- | ------------------------------ |
| Both sides changed the title or the weight of a synced ticket | Keep the most recent change    |
| Both sides changed the progress                               | The same, as before            |
| Both sides changed the setup of the ticket database           | Ask one question for the setup |
| Both sides changed `syncTickets`                              | Keep the most recent change    |

### Duplicates

Two tickets can have the same page. This occurs if one member selects a regular ticket and a different member gets a new one.
After a pull, todai keeps only one of them, in the same transaction.

1. todai keeps the ticket with the oldest `createdAt`. If the times are equal, it keeps the one with the smaller ID.
2. An empty day, sprint, assignee, or estimate gets the value of the other ticket. It is urgent if one of them was.
3. The tags and the links of the two tickets merge.
4. If the two descriptions are different, todai adds the other one after the one that it keeps.
5. It deletes the other ticket.

## Local storage

The migrations `2026-12-22_05-synced_tickets/up.sql` and `2026-12-22_06-notion_pull_requests/up.sql` contain these changes.
The older migrations do not change.

| Table                    | Contents                                                             |
| ------------------------ | -------------------------------------------------------------------- |
| `tickets`                | New column `notion_page_id`, with an index                           |
| `chantiers`              | New column `sync_tickets`                                            |
| `notion_database`        | New column `tickets`: this field of `notion.json`                    |
| `chantier_ticket_checks` | The times of the last checks of each synced chantier, by page. Local |
| `notion_pull_requests`   | The address of each known pull request, by page. Local               |

- The status and the people stay in the snapshot of the link to the page. The snapshot also gets the IDs of the people.
- For this database, the snapshot uses the selected people column. For the other databases, it does not change.
- A current workspace opens without a change to its tickets.

## Messages

| Case                                                | Text                                                                  |
| --------------------------------------------------- | --------------------------------------------------------------------- |
| Closed checkbox                                     | Its status comes from Notion                                          |
| A selected column does not exist anymore            | "Status" is no longer in the Tickets database. Choose another column  |
| The token cannot read the ticket database           | todai can't read the Tickets database. Tickets keep their last values |
| Pages without access                                | 2 tickets can't be read in Notion anymore                             |
| Tickets that left the chantier                      | 3 tickets left this chantier in Notion. The one you used was kept     |
| No relation from the chantiers to a ticket database | The Chantiers database has no relation to tickets                     |

## Implementation

| Module                                     | Contents                                                  |
| ------------------------------------------ | --------------------------------------------------------- |
| `src-tauri/src/notion/client.rs`           | The query with a filter on a relation                     |
| `src-tauri/src/notion/snapshot.rs`         | The two sides of a relation, and the IDs of the people    |
| `src-tauri/src/notion/tickets.rs`          | The values of a ticket from a page. It has no database    |
| `src-tauri/src/commands/ticket_sync.rs`    | Setup, start, and stop                                    |
| `src-tauri/src/commands/synced_tickets.rs` | The changes of the tickets. It has no network             |
| `src-tauri/src/commands/ticket_refresh.rs` | The checks                                                |
| `src-tauri/src/commands/link_statuses.rs`  | The change of a synced ticket after each read of its page |
| `src-tauri/src/commands/tickets.rs`        | The backlog, and the refused changes                      |
| `src-tauri/src/team/`                      | The new fields, their merge, and the duplicates           |
| `src/lib/domains/tickets/`                 | The switch, the windows, and the read-only values         |
| `src/lib/domains/integrations/`            | The setup in the settings                                 |

The domain `planning` uses no other domain. Thus, the route puts the switch of `tickets` on the page of the chantier.

## Alternatives

- **Synchronize all the linked chantiers.** Refused by the user. A workspace could get thousands of tickets.
- **Select each ticket.** Refused by the user. New tickets would wait for an answer.
- **Complete a synced ticket in todai too.** Refused by the user. The progress would be different from Notion.
- **Keep "Doing" in todai.** The board would show a ticket in "To do" while a teammate works on it.
- **Keep the synced tickets local.** A teammate without a Notion connection would see an empty chantier and an empty sprint.
- **Read each pull request alone.** A chantier with 1,000 tickets would need more than 1,000 requests.
- **Find the pull requests in the text of the page.** Each page would need its own requests. The relation is sufficient.
- **Set the assignee from Notion.** todai knows the Notion account of the connected user only. A different change can add this.

## Assumptions to confirm

- No team uses the team files yet. If a team uses them, this change needs `formatVersion` 2.
- One ticket database is sufficient for a workspace.
- The connected Notion user is the person in the people column.
