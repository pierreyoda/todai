# People in Team

Status: proposed. The user selected the drawing "Constellation" from three mockups.

## Why

The user selects the people of the team in "Settings › Team". But only Team Recap uses this selection.
The page of a sprint shows only "Everyone" or "Mine". The pages of the chantiers do not show who works on them.
Also, the link between a person of Notion and their GitHub account is difficult to see.

## What changes

- The section "People in Team Recap" becomes "People in Team". Sprints, Chantiers, and Team View use it.
- Each person can have a GitHub account of the team. This link is optional.
- The page "Team Recap" becomes "Team View", with two tabs: "Recap" and "Constellation".
- The Constellation is an animated drawing of the people and of their chantiers. It fills the page.
- The page of a sprint and the page of a chantier get a row of people. The list of the chantiers gets it too.
- A click on a person shows only their tickets. The progress of the page highlights their portion.
- The list of the chantiers shows who works on each chantier.

## Impact

- There is no migration. The tables `recap_people`, `recap_state`, and `notion_people` stay the same.
- The file `recap.json` keeps its name and its format. `formatVersion` does not change.
- A teammate with an older version continues to synchronize. This version shows the same people in Team Recap.
- In a sprint, the row of people replaces the filter "Everyone" and "Mine".
- In a sprint and in a chantier, the row also replaces the menu of the assignees. The other pages keep this menu.
- One new command reads the number of tickets of each person. It changes nothing.
- todai sends no new request to Notion or to GitHub.

## Capabilities

- `people-in-team`: the selection, the GitHub accounts, the Constellation, and the row of people.
- `team-recap`: the selection of the people moves to `people-in-team`.
- `team-files` and `team-sync`: the new name of the section.
- `notion-sprint-tickets`: the row of people replaces the filter "Mine".

## Out of scope

- A change of the people of a ticket from todai. Notion decides who has a synced ticket.
- A GitHub account that is not in the team.
- The photos of the people.
- The people in the list of the sprints, on the day pages, and in the backlog.
- A ranking or a score of the people.
- More than one group of people in a workspace.
