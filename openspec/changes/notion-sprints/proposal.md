# Sprints from Notion

Status: approved. The user accepted the six decisions at the start of `design.md`.

## Why

The team plans its sprints in Notion. In todai, the user must create the same sprints again, with the same days.
The user must also compare the two tools to know which tickets belong to the current sprint.

## What changes

- The page of the sprints gets a button: "Get sprints from Notion".
- After one confirmation, the current sprint and the next three sprints are in todai. New sprints arrive without a question.
- Notion decides the name and the days of these sprints. The user writes the goal in todai.
- A todai sprint with the same days as a Notion sprint becomes this sprint. It keeps its tickets and its goal.
- todai offers to move the tickets that are in a different sprint in Notion. Nothing moves before the user accepts.
- The user can still create other sprints.
- todai never writes to Notion.

## Impact

- `notion.json` gets the setup of the sprint database. The file of a sprint gets the field `notionPageId`.
- A new field needs a new `formatVersion`, unless no team uses the current version.
- The names and the days of the sprints go to the team folder.
- The current workspaces open without a change to their sprints.

## Capabilities

- `notion-sprints`: the setup, the sprints, the checks, and the offer to move tickets.
- `ticket-planning`: the changes to the sprints, and the message at the end of a sprint.
- `team-files`: the new fields.
- `team-sync`: the merge of sprints from Notion, and duplicates.

## Out of scope

- Changes to Notion from todai.
- A move of a ticket without a question.
- Notion tickets that are not in todai. The synchronization of a chantier adds them.
- More than one sprint for a ticket in todai.
- More than one sprint database for a workspace.
