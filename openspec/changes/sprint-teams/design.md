# Design

## Decisions of the user

| Question                 | Decision                                                             |
| ------------------------ | -------------------------------------------------------------------- |
| Which teams              | The teams of the Notion database that the tickets have a relation to |
| Who the selection is for | Everyone, for each sprint                                            |
| Tickets of the user      | Always synced, whatever their team                                   |

## Data

The file of a sprint, and its row in the workspace, can have two more fields:

```json
{
  "teams": {
    "column": { "id": "tM%3Ds", "name": "Teams" },
    "picked": [{ "id": "0b7c1f7a2f0e4a579d6c3f1f0c5a9e77", "name": "Team A" }],
    "withoutTeam": true
  },
  "teamPeople": ["0b7c1f7a-2f0e-4a57-9d6c-3f1f0c5a9e88"]
}
```

- Without `teams`, the sprint gets all its tickets. This is the state of each sprint from before this change.
- `picked` is `null` when the user selects all the teams. Then a new team in Notion is also in the selection.
- `teamPeople` has the members whose own tickets are always in the sprint. Each member adds their Notion ID.
- This list is necessary because the teams are shared. Without it, one member removes the tickets of a different member.

The migration adds the two columns to `sprints`, as JSON. It also adds two local data:

- `sprint_ticket_checks.teams`: the teams of the last check. A difference starts a full check.
- `sprint_outsiders`: the pages that Notion has in a synced sprint, but that its teams do not have.

## Tickets of a sprint

The first line that applies decides:

| Ticket in the sprint in Notion                | Result            |
| --------------------------------------------- | ----------------- |
| All the teams, and the tickets without a team | In the sprint     |
| It has a person of `teamPeople`               | In the sprint     |
| Notion does not give its team column          | No change         |
| It has a selected team                        | In the sprint     |
| It has no team                                | As `withoutTeam`  |
| Notion does not give all its teams            | No change         |
| All the other tickets                         | Not in the sprint |

A ticket that is not in the sprint follows the current rules for a page that leaves the sprint.
Thus, todai deletes it if nobody used it. If not, it stays as a regular ticket.
A ticket of a synced chantier stays synced, without the sprint.

## Requests to Notion

- The checks ask for all the tickets of the sprint, as before. todai applies the teams to the answer.
- Thus, a quick check also finds a ticket that goes to a different team. A filter in Notion cannot do this.
- todai asks for pull requests and chantiers only for the tickets that stay.
- The window reads the tickets one time. The next step uses the same tickets.
- The window also reads the database of the teams, for their names and their members.

## Column of the teams

- The candidates are the relations of the ticket database to a database that todai does not use.
- todai suggests the column of the sprint, or else the column of the last sprint with teams.
- Without them, todai suggests a column with a name such as "Teams".
- If todai has no suggestion, the user selects the column, or synchronizes all the tickets.
- Notion hides the relation if the integration has no access to the teams. The window tells how to give this access.

## First selection in the window

1. The teams of the sprint, if it is already synced.
2. The teams of the last sprint that has a selection.
3. The teams that have the user as a member in Notion.
4. No team.

## Merge

| Field        | Rule                                            |
| ------------ | ----------------------------------------------- |
| `teams`      | The most recent selection                       |
| `teamPeople` | The additions and the removals of the two sides |

A pull can merge two sprints with the same page. The sprint that stays keeps its teams if it is synced.
If it is not synced, it gets the teams of the synced one.
