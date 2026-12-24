# Donut chart on the page of a chantier

Status: approved. The user selected the layout "beside the title".

## Why

The page of a chantier shows its progress as a bar and a line of text.
A donut chart shows the parts of the work and the percentage together, beside the title.
The user can also point at a part to read its number.

## What changes

- The page of a chantier shows a donut chart on the left of its title, and not the progress bar.
- The donut has four parts: completed, almost done, in progress, and to do.
- The number of tickets of each part is always visible next to the donut.
- The donut and the numbers react together when the user points at one of them.
- The donut lights up the ticket that the user points at, as the bars of Team Recap do.
- The application gets shared components for charts, which other pages can use later.

## Impact

- The application gets the dependency `d3-shape`, and its types for the development.
- The database, the Rust code, and the files of the team do not change.
- The page of a chantier no longer shows the same chart as the page of a sprint.

## Capabilities

- `chantier-progress`: the donut chart on the page of a chantier.

## Out of scope

- The list of the chantiers, the pages of the sprints, and Team Recap. They keep their bars.
- A click on a part to filter the tickets.
- Charts with axes.
