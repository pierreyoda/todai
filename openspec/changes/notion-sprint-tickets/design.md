# Design: tickets of a sprint from Notion

This change extends `notion-tickets` and `notion-sprints`. The rules of these two changes stay, if this file does not change them.

## Decisions

The user made the first six decisions. The other decisions are part of this proposal.

| Subject              | Decision                                                                              |
| -------------------- | ------------------------------------------------------------------------------------- |
| Which tickets        | All the tickets of the sprint, for all the people                                     |
| Which sprints        | The user starts the synchronization for each sprint                                   |
| Sprint of a ticket   | Notion decides                                                                        |
| Missing chantiers    | todai adds them all                                                                   |
| Place of these       | A separate section, and the end of the menus                                          |
| End of a sprint      | All the tickets stay                                                                  |
| Setup                | The ticket database and the sprint database of the workspace. There is no new setup   |
| Values of a ticket   | The same as for a synced chantier                                                     |
| More than one sprint | todai uses one synced sprint: the current one, then the next one, then the last ended |
| Ended sprint         | It never takes a ticket from a different sprint                                       |
| Deleted chantier     | todai does not add a chantier that the user deleted or unlinked                       |
| Checks after the end | One full check, then only "Refresh"                                                   |
| Shared data          | The switch of the sprint, the mark of an added chantier, and the tickets              |
| Local data           | The times of the checks, the filter, the sort, and the hidden messages                |

## Terms

| Term           | Meaning                                                               |
| -------------- | --------------------------------------------------------------------- |
| Synced sprint  | A linked sprint whose switch is on                                    |
| Synced ticket  | A ticket with a `notionPageId`, as before                             |
| Added chantier | A chantier that todai added for a ticket of a sprint. It has a mark   |
| Placed ticket  | A synced ticket in a synced sprint that its page belongs to in Notion |

A ticket stays synced while its page belongs to a synced chantier or to a synced sprint.

## Sprint of a ticket

In Notion, a ticket can have more than one sprint. A team often adds the next sprint and keeps the old one.
In todai, a ticket has one sprint. Each check of a page decides this sprint again.

todai looks only at the synced sprints that the page belongs to:

1. If the ticket is complete and is in one of them, it does not move.
2. If one of them is current, the ticket goes to it.
3. If not, the ticket goes to the first one that is next.
4. If all of them ended, only a new ticket goes to the last one.
   At the start of the synchronization, a ticket without a sprint in todai goes to it too.
5. If there is none, and the ticket was a placed ticket, it leaves its sprint.
6. If there is none, and a person selected the sprint in todai, the ticket stays in it.

| Case                                                               | Result                                             |
| ------------------------------------------------------------------ | -------------------------------------------------- |
| The page is in Sprints 42 and 43. Only Sprint 42 is synced         | The ticket is in Sprint 42                         |
| Then Sprint 42 ends, and the user starts Sprint 43                 | The ticket goes to Sprint 43, if it is incomplete  |
| The two sprints are synced, and Sprint 42 is current               | The ticket stays in Sprint 42 until its end        |
| The two sprints are synced, and Sprint 42 ended                    | An incomplete ticket goes to Sprint 43             |
| A finished ticket is in Sprint 42 and gets Sprint 43 in Notion     | The ticket stays in Sprint 42                      |
| The user moves a ticket from an ended sprint to a different sprint | It stays there, because an ended sprint takes none |
| The page is in no synced sprint. The user selected an own sprint   | The ticket stays in the own sprint                 |

- "Current", "next", and "ended" use the date of the computer.
- A page tells its first 25 sprints. If it has more and none of them is synced, the sprint does not change.
- The last known sprints of the page tell if a ticket is a placed ticket. Thus, no new column is necessary.
- The user can also put other tickets in a synced sprint. The checks do not move them.

### Locked sprint

The user cannot change the sprint of a placed ticket before the end of this sprint. Its text is "Its sprint comes from Notion".
After the end, the user can move the ticket. The offers of `notion-sprints` can then move it too.
todai also refuses this change in the Rust commands, not only in the screens.

### Tickets that continue

An incomplete ticket leaves an ended sprint when Notion has it in the next synced sprint. The ended sprint then shows fewer tickets.
Its page shows "24 tickets continue in a later sprint". Without this line, the progress would be incorrect.
The number comes from the last known sprints of the tickets. A teammate without a Notion connection does not see it.

## Chantier of a ticket

Notion decides the chantier, as before. But todai now also uses the chantiers that are not synced.
todai selects the first chantier that agrees with one of these lines:

1. A synced chantier.
2. A linked chantier of the user, without the mark.
3. An added chantier.
4. A page of the chantier database that todai does not have. todai adds it.

- If more than one chantier agrees with a line, the ticket stays in its chantier if this one agrees too.
- If not, todai uses the order of Notion.
- Thus, a ticket leaves an added chantier when the user imports or synchronizes a different chantier of its page.
- If the page has no chantier in Notion, the ticket has none. The user cannot select one.
- For a ticket that is only in a synced chantier, the rules of `notion-tickets` stay. todai adds no chantier for it.
- todai ignores a page that is not in the chantier database, or that the token cannot read.
- todai does not add a chantier that the user deleted or unlinked. It uses the next line, or none.

### Added chantiers

todai adds a chantier as the import does: the same ID, name, color, and completion. It also sets the mark.
The synchronization of its tickets is off.

| Screen                    | Change                                                                        |
| ------------------------- | ----------------------------------------------------------------------------- |
| List of the chantiers     | A closed section "From the sprints" after the other sections, with its number |
| Page of an added chantier | "Move to my chantiers"                                                        |
| Menu to select a chantier | The added chantiers come last, in the group "From the sprints"                |
| Import window             | An added chantier is still selectable. The import removes its mark            |
| Suggestions               | An added chantier can still be a suggestion. Its import removes its mark      |

- In the section, the incomplete chantiers come first, then the complete ones.
- A selector above them shows the chantiers of one lead, of the user, or without a lead. It has the name of the column in
  Notion. The computer keeps the selection.
- Each row of the section has the buttons "Move to my chantiers" and "Dismiss".
- These actions remove the mark: the button "Move to my chantiers", the import, the start of its synchronization, and the change of its notes.
- The checks of the chantiers refresh the added chantiers too. They read the full database, so the requests do not change.
- todai deletes an added chantier when it has no ticket and no notes. It does this at a full check and at a stop.
- This deletion removes its `notionPageId`. If a ticket needs the chantier again, todai restores it by its ID.

### Dismissed chantiers

The user can dismiss an added chantier that is not useful to them.

| Screen                       | Change                                                                   |
| ---------------------------- | ------------------------------------------------------------------------ |
| List of the chantiers        | The chantier is not in its section, or in its number                     |
| End of the section           | "Show 3 dismissed" opens their list, with "Restore" and "Restore all"    |
| Page of a dismissed chantier | "You dismissed it", with "Restore"                                       |
| Menu to select a chantier    | The chantier is not there, but a ticket that has it continues to show it |
| Suggestions                  | The chantier is not a suggestion                                         |

- The tickets do not change. The checks continue to refresh the chantier.
- A message confirms the action. It has the button "Undo".
- The chantier stays dismissed if todai deletes it, then restores it for a ticket.
- The actions that remove the mark also cancel the dismissal. The deletion by the user does too.
- The dismissal is only on this computer. It does not change the date of the last update of the chantier.

### Selection of more than one chantier

- When the pointer is on a row, the color of the chantier becomes a checkbox. There is no selection mode to start.
- When a chantier is selected, all the checkboxes show. A click on a row then selects it, and does not open its page.
- Shift with a click selects all the rows from the last selected row.
- The checkbox "Select all" is above the rows. It selects only the chantiers that the filter shows.
- During a selection, a bar replaces the filter. It shows the number of selected chantiers, "Move to my chantiers",
  "Dismiss", and "Clear". It stays visible when the user scrolls.
- If the action fails, the selection stays.

## Start of the synchronization

The switch opens the window of `notion-tickets`. If the workspace has no ticket database, the window first asks for it.

1. The window shows the number of tickets, of finished tickets, and of tickets of the user.
2. It shows the number of chantiers to add, with their names.
3. It shows how many tickets move from a different sprint of todai.
4. It shows the regular tickets with a link to one of these pages. The user selects those to sync.
   If a ticket has links to more than one page, the window shows it one time for each page. The user selects one page.
5. If the workspace has a team, it tells that the next push shares the titles, with the number of files.
6. The user confirms. todai writes the chantiers and the tickets in one transaction.

- The switch appears on each linked sprint whose page is available. An own sprint does not have it.
- The user can also start it for a sprint that ended.
- The tickets that a synced chantier already has do not change, except their sprint.
- If the user does not select a regular ticket, todai creates a new ticket, as for a chantier.
- If the ticket database has no relation to the sprint database, the window shows the cause and starts nothing.

### Next sprint

On the last day of a synced sprint and after its end, the page of the sprints shows a message: "Sync the tickets of Sprint 43 too".
The page of the two sprints shows it also. Its button opens the start window. "Not now" hides the message for this sprint.
todai starts nothing without the user.

## Stop of the synchronization

The window shows three numbers before the user confirms.

| Ticket                              | Result                                    |
| ----------------------------------- | ----------------------------------------- |
| It is in a synced chantier          | It stays synced, and stays in the sprint  |
| It is in none, and nobody used it   | todai deletes it                          |
| It is in none, and a person used it | It becomes a regular ticket in the sprint |

- The stop of a chantier has the same rule. A ticket that a synced sprint also has stays synced.
- The stop of the sprint database, or a different ticket database, also stops all the synced sprints.
- "Keep it as your own" on a sprint whose page is gone also stops its synchronization.
- When the user starts again, the deleted tickets and the deleted chantiers return.

### Unused tickets

The rule of `notion-tickets` says that an unused ticket has no sprint. This change replaces this condition:

- Its sprint is empty, or it is a placed ticket.

Thus, a sprint from Notion is not a value of the user. A sprint that the user selected is one.

## Page that leaves the sprint

| The page now belongs to                  | Result                                                            |
| ---------------------------------------- | ----------------------------------------------------------------- |
| A different synced sprint                | The ticket goes to this sprint, with the rules above              |
| No synced sprint, but a synced chantier  | A placed ticket leaves its sprint and stays in the chantier       |
| No synced sprint, and no synced chantier | todai deletes the ticket if nobody used it. If not, it is regular |
| The trash                                | The same                                                          |
| No access, or the page does not exist    | The ticket stays with its last values. The sprint shows a message |

- A placed ticket that becomes regular leaves the sprint and the chantier. It keeps its link to the page.
- A ticket that leaves its synced chantier, but is in a synced sprint, stays synced. It gets its new chantier.
- The page of the sprint shows the number of tickets that the user deleted, with "Restore", as for a chantier.

## Checks

| Check | When                                                             | Contents                                              |
| ----- | ---------------------------------------------------------------- | ----------------------------------------------------- |
| Quick | The user opens the page of the sprint, and then each 5 minutes   | The tickets of the sprint that changed                |
| Full  | "Refresh", a new setup, or a last full check that is one day old | All its tickets, then each placed ticket not returned |
| Full  | The first check after the start or the end of a synced sprint    | The same                                              |
| Links | A different screen shows a synced ticket, as before              | The page of each ticket                               |

- The full check at the start of a sprint is necessary. The tickets move because of the date, not because of a change in Notion.
- After the end, a sprint gets one full check when the user opens its page. After this, only "Refresh" does a check.
- The page of an ended synced sprint does no links check for its synced tickets. If not, it could ask for 500 pages.
- There is one exception: a link to GitHub without a status. todai asks for it one time, in groups.
- A quick check also renews the time of the tickets that did not change, as for a chantier.
- The check of the sprints still reads the tickets of the user. It can move them. It creates no ticket.
- The checks use the same queue as the chantiers and the links.
- If a full check stops before the end, todai removes no ticket. The next check is then a full check again.

### Requests

This is the number of requests for a sprint with 600 tickets and 50 new chantiers:

| Request                                   | Start     | Full check | Quick check |
| ----------------------------------------- | --------- | ---------- | ----------- |
| Columns of the ticket database            | 1         | 1          | 1           |
| Tickets, in groups of 100                 | 6         | 6          | 1           |
| New pull requests, for 100 tickets        | 6 at most | 0 or more  | 0 or more   |
| New chantiers, from the chantier database | 7         | 0          | 0           |

- If more than 5 chantiers are new, todai reads the full chantier database. A database of 600 pages needs 7 requests.
- If 5 or less are new, todai reads each page.
- The start needs about 20 requests. A sprint with about 500 tickets and 50 new chantiers needed 19 seconds.
- A full check of this sprint needed 5 seconds, and a quick check needed 1 second.
- The window shows the number of tickets while it reads them.

## Page of the sprint

- A filter has two values: "Everyone" and "Mine". The first value is "Everyone". This computer keeps the choice.
- The page shows this filter only if the sprint has synced tickets. All the regular tickets are those of the user.
- "Mine" uses the rule of the backlog. It shows the regular tickets too, and the synced tickets of the user.
- The header shows the progress of all the tickets. With "Mine", it also shows the progress of these tickets.
- With "Mine", the user cannot drag the tickets to change their order, as with the other filters.
- The sort by title or by status is available, with the same window for the statuses.
- All the sprints have one sort, and all the chantiers have a different one. This computer keeps them.
- The list shows 50 incomplete tickets, then 50 more with "Show more". Each column of the board does the same.
- This limit applies to the sprints and to the chantiers.
- The menus show the added chantiers last, below the title "From the sprints".
- A menu makes its items when the user opens it. Before, 50 tickets with 500 chantiers needed 0.8 seconds.
- With 10,000 tickets and 500 chantiers, each page now needs less than 0.3 seconds.
- The backlog does not change: it shows only the tickets without a sprint, and only those of the user.

## End of a sprint

The current message offers to move all the incomplete tickets. For a synced sprint, it must not move the tickets of other people.

- The message counts only the regular tickets and the synced tickets of the user.
- It does not count a ticket that Notion has in the next synced sprint, because the next check moves it.
- If the next sprint is not synced, the message "Sync the tickets of Sprint 43 too" comes first.

### Offers to move tickets

- todai does not offer a move to a synced sprint. The check moves the synced tickets.
- A regular ticket gets no offer for a synced sprint. The user already decided about it in the start window.
- A placed ticket gets no offer before the end of its sprint.
- After the end, the offers for a sprint that is not synced operate as before.

## Team files

The file of a sprint gets `syncTickets`, and the file of a chantier gets `fromSprint`.

`sprints/<id>.json`:

```json
{
  "syncTickets": true
}
```

`chantiers/<id>.json`:

```json
{
  "fromSprint": true
}
```

- `syncTickets` can be `true` only if the sprint has a page.
- `fromSprint` can be `true` only if the chantier has a page and its `syncTickets` is `false`.
- A deleted chantier without a page can also have it. Thus the computer of a teammate can restore this chantier.
- The IDs of the tickets, the links, and the chantiers come from their pages, as before. Two members get the same files.
- A teammate without a Notion connection sees the tickets of the last push.
- A push does not contain the chantiers that the user dismissed: no new file, no change, and no deletion. The preview and
  the number of changes do not contain them. The numbers in the window that creates a team do not contain them.
- The tickets of a dismissed chantier are in the push, with its ID. A teammate who does not have this chantier sees them
  without a chantier. If their computer checks the sprint, todai adds the chantier there.
- The user can dismiss a chantier that is in an open pull request. The next push then removes its file from there.
- A pull continues to update a dismissed chantier. Without this rule, its return could replace the values of the team.
- If a teammate moves the chantier to the chantiers of the user, it stays dismissed on this computer.
- A sprint with 600 tickets adds more than 600 files.
- With a simulated GitHub, a push of 700 tickets needed 24 requests, and a pull needed 13. Their time on GitHub is not known.

### Merge

| Case                                                              | Result                      |
| ----------------------------------------------------------------- | --------------------------- |
| Both sides changed `syncTickets` of a sprint                      | Keep the most recent change |
| Both sides changed `fromSprint`                                   | Keep `false`                |
| Both sides changed the sprint or the chantier of a synced ticket  | Keep the most recent change |
| Both sides changed the sprint or the chantier of a regular ticket | Ask, as before              |

- Two members can check at different times. Without this rule, one sprint could ask hundreds of questions.
- This rule also applies to a synced ticket whose sprint a person selected. The file of the ticket cannot tell the difference.
- If the merge gives an incorrect sprint, the next check corrects it for a placed ticket.
- If two chantiers or two sprints have the same page, the rules for duplicates stay. The one that stays has the mark only if both have it.
- The sprint that stays is synced if one of them was.

## Local storage

The migration `2026-12-22_09-sprint_tickets/up.sql` contains these changes. The older migrations do not change.
The migration `2026-12-22_10-unlinked_chantiers/up.sql` adds the column `unlinked_at` to `notion_seen_pages`. This column tells which chantiers the user unlinked.
The migration `2026-12-23_01-dismissed_chantiers/up.sql` adds the column `dismissed_at` to `chantiers`. This column is local.

| Table                  | Contents                                                                          |
| ---------------------- | --------------------------------------------------------------------------------- |
| `sprints`              | New column `sync_tickets`                                                         |
| `chantiers`            | New column `from_sprint`                                                          |
| `sprint_ticket_checks` | The times of the last checks of each synced sprint, by page, and the setup. Local |
| `ticket_sprint_pages`  | The view also gives the complete tickets, and tells if each sprint is synced      |

The offers continue to use only the incomplete tickets.

## Messages

| Case                                        | Text                                                              |
| ------------------------------------------- | ----------------------------------------------------------------- |
| Locked sprint                               | Its sprint comes from Notion                                      |
| No relation from the tickets to the sprints | The Tickets database has no relation to your sprints              |
| Chantiers to add                            | 50 chantiers will be added, in "From the sprints"                 |
| Tickets that continue                       | 24 tickets continue in a later sprint                             |
| Tickets that left the sprint                | 3 tickets left this sprint in Notion. The one you used was kept   |
| Pages without access                        | 2 tickets can't be read in Notion anymore                         |
| Ended sprint                                | This sprint ended: its tickets don't refresh on their own anymore |
| Next sprint                                 | Sync the tickets of Sprint 43 too                                 |

## Implementation

| Module                                     | Contents                                                          |
| ------------------------------------------ | ----------------------------------------------------------------- |
| `src-tauri/src/notion/tickets.rs`          | The query of one sprint, and the sprints of each page             |
| `src-tauri/src/commands/ticket_places.rs`  | The sprint and the chantier of a ticket                           |
| `src-tauri/src/commands/synced_tickets.rs` | The values of a ticket, and the unused tickets                    |
| `src-tauri/src/commands/ticket_sync.rs`    | The start and the stop, for a chantier or for a sprint            |
| `src-tauri/src/commands/ticket_refresh.rs` | The checks, for a chantier or for a sprint                        |
| `src-tauri/src/commands/chantiers.rs`      | The added chantiers, and their mark                               |
| `src-tauri/src/commands/sprints.rs`        | The stop with the sprint database                                 |
| `src-tauri/src/commands/sprint_offers.rs`  | The offers that go away                                           |
| `src-tauri/src/commands/tickets.rs`        | The locked sprint, and the filter "Mine"                          |
| `src-tauri/src/team/`                      | The new fields, their merge, and the duplicates                   |
| `src/lib/domains/tickets/`                 | The switch, the windows, the filter, the sort, and the long lists |
| `src/lib/domains/planning/`                | The section "From the sprints", and the menus                     |

- The commands of the synchronization get a scope: a chantier or a sprint. There is no second copy of this code.
- The domain `planning` uses no other domain. Thus, the route puts the switch of `tickets` on the page of the sprint.

## Alternatives

- **Synchronize only the tickets of the user.** Refused by the user. The page would not show the full sprint.
- **One switch for all the sprints.** Refused by the user. The user wants to select each sprint.
- **Offer each move.** Refused by the user. The sprint in todai would be different from Notion.
- **Tickets without their chantier.** Refused by the user. Most tickets of a sprint are not in a chantier of the user.
- **Added chantiers in the normal list.** Refused by the user. A sprint can add 50 chantiers to a list of 5.
- **Remove the tickets of an ended sprint.** Refused by the user. todai keeps them all.
- **Several sprints for a ticket.** An ended sprint would keep all its tickets. But each ticket would count more than one time.

## Assumptions to confirm

- No team uses the team files yet. If a team uses them, this change needs a new `formatVersion`.
- A workspace with 10,000 tickets stays fast. Step 6 of `tasks.md` measures it.
- GitHub accepts a push with more than 600 new files. Step 6 measures it also.
