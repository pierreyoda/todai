# Charts of the sprints and the chantiers

Status: proposed. The user approved the mockup of the view "Charts", and the use of the Notion column "Date PROD".

## Why

The progress bar shows the state of a sprint now. It does not show if the sprint is late, or if its scope became larger.
No screen shows which tickets stay in the same status for a long time.
The user cannot tell when a chantier will probably end.

For a synced ticket, todai keeps the last edit of its page as its completion date. This date is often incorrect.
Notion has a better source: one date column for each important status, for example "Date PROD".

## What changes

- The page of a sprint and the page of a chantier get a third view, "Charts", after "List" and "Board".
- The view of a sprint has four cards:
  - the progress of the sprint, with its scope and an even pace;
  - the days of each ticket in its current status;
  - the usual time in each status;
  - the points of each chantier.
- The view of a chantier has the first three cards. Its progress is by week, with a probable end.
- todai reads the date of each status from Notion. The user can change the column of each status in the settings.
- todai records when a ticket enters or leaves a sprint or a chantier.

## Impact

- There are two migrations. They add columns and tables, and they change no existing value.
- After the first migration, todai reads all the synced tickets from Notion one time.
- todai sends no other request to Notion, because it already asks for all the date columns.
- `completedAt` does not change. The files of the team and their format do not change.
- The recorded history and the selected columns stay in the workspace. todai does not share them.
- The design system gets three charts. There is no new dependency.

## Capabilities

- `planning-charts`: the view "Charts" and its cards.
- `status-dates`: the date of each status, from Notion.
- `scope-history`: when the tickets enter and leave a sprint or a chantier.

## Out of scope

- The velocity of the sprints. It is useful only after four or five sprints.
- The pull requests that wait for a review, and the activity of each chantier in the list of the chantiers.
- A roadmap, because most of the chantiers have no due day.
- The completed points of each person.
- A filter of the charts by person or by tag.
- A setting for the limit of 10 days, and the public holidays.
