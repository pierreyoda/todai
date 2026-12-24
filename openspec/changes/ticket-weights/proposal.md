# Progress by the weights of the tickets

Status: approved. The user selected the median of the group, in all the places that show a progress.

## Why

The bars and the donut give the same place to each ticket. A ticket of 13 points thus counts as much as one of 1 point.
The team gives a weight to its tickets in Notion, and todai already reads it as an estimate in points.

## What changes

- The parts of each bar, the parts of the donut, and the percentage depend on the weights of the tickets.
- A ticket without a weight counts as the median of the weights in its sprint or in its chantier.
- The bars of the sprints and of the chantiers show their percentage as text, before the number of tickets.
- The page of a sprint and the page of a chantier tell what the tickets without a weight count as.
- The light on a ticket is as large as the weight of this ticket.

## Impact

- One file of the frontend has all the calculation, with unit tests.
- The Rust code gives the number of tickets for each weight. It does not know the median.
- The database, the files of the team, and Notion do not change.

## Capabilities

- `ticket-weights`: the progress by the weights of the tickets.

## Out of scope

- A change of the weight of a ticket in Notion from todai.
- A setting for the tickets without a weight.
- The calendar and the statistics of a month. They continue to count the tickets.
