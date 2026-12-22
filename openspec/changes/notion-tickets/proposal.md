# Synchronize the tickets of a chantier from Notion

Status: in review. The user made the four decisions at the start of `design.md`.

## Why

A chantier from Notion shows its name and its status in todai, but not its tickets.
The user must create each ticket again, and must then copy each change by hand.

## What changes

- The page of a linked chantier gets a switch: "Sync tickets from Notion".
- When the switch is on, all the Notion tickets of the chantier are in todai. New tickets arrive without a question.
- Notion decides the title, the progress, and the weight of these tickets. The user cannot change them in todai.
- The user plans these tickets in todai: the day, the sprint, the order, the tags, and the description.
- Each of these tickets gets links to the GitHub pull requests of its page in Notion.
- The backlog shows only the synced tickets that are assigned to the user.
- todai never writes to Notion.

## Impact

- `notion.json` gets the setup of the ticket database.
- The file of a chantier gets the field `syncTickets`. The file of a ticket gets the field `notionPageId`.
- A new field needs a new `formatVersion`, unless no team uses the current version.
- The titles and the pull requests of all the synced tickets go to the team folder. Each person with access to the repository can read them.
- "Nothing is ever completed on its own" stays true for links, but not for synced tickets. The settings must tell this.

## Capabilities

- `notion-tickets`: the switch, the setup, the synchronization, and the screens.
- `ticket-planning`: the backlog.
- `team-files`: the new fields.
- `team-sync`: the merge of synced tickets, and duplicates.

## Out of scope

- Changes to Notion from todai.
- Pull requests that only the text of a Notion ticket contains.
- The text and the comments of the Notion tickets. todai opens the page in Notion.
- The sprints of the Notion tickets. A different change can add them.
- A relation between the people in Notion and the members of the team in todai.
- The Notion tickets without a chantier.
- A synchronization while the application shows none of these tickets.
