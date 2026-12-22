# Import chantiers from Notion

Status: in review. The user approved the mockups and the four decisions at the start of `design.md`.

## Why

A team plans its chantiers in a Notion database. In todai, the user must create the same chantiers again.
The copies then become incorrect when a person changes the name, the status, or the due date in Notion.

## What changes

- The user selects one Notion database for the chantiers of a workspace.
- The user selects the chantiers to import. todai then suggests the new ones that match the filters.
- todai reads the name, the status, the type, the lead, the due date, and the number of tickets from Notion.
- todai refreshes these values while the user looks at the chantiers. It never writes to Notion.
- A chantier becomes complete when its status in Notion is one of the finished statuses.
- The list of chantiers has one section for each status. The page of a chantier shows the values from Notion.
- todai offers to add the tickets whose Notion page belongs to the chantier.
- A chantier without a Notion page works as before. The user can link it to a page.

## Impact

- The team folder gets a new file, `notion.json`. The file of a chantier gets a new field, `notionPageId`.
- A new file or field needs a new `formatVersion`, unless no team uses the current version.
- Thus, this change goes into `feature/team-synchronization` before the merge into `main`.
- The names of the imported chantiers are in the team folder. Each person with access to the repository can read them.

## Capabilities

- `notion-chantiers`: the database, the import, the refresh, and the screens.
- `team-files`: the new file and the new field.
- `team-sync`: the merge of linked chantiers, and duplicates.

## Out of scope

- Changes to Notion from todai.
- The text of the Notion pages. todai opens the page in Notion.
- The creation of todai tickets from Notion tickets.
- More than one Notion database for the chantiers of a workspace.
- The import of sprints from Notion.
- A refresh while the user does not look at the chantiers.
