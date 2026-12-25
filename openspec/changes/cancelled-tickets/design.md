# Design

## Decisions

1. The user can select the statuses, because each Notion database has its own statuses.
2. "Annulation", "Annulé", "Cancelled", and "Canceled" are cancelled at first.
3. The cancelled state has priority over the completed state. Notion can put a cancelled status in a finished group.
4. The selection is for the workspace and is not shared. The teammates get the same first selection.

## State of a ticket

todai uses the first line that applies:

| Condition                                          | State       | Part of the bar        |
| -------------------------------------------------- | ----------- | ---------------------- |
| The ticket is synced and its status is cancelled   | Cancelled   | Dots, after the bar    |
| The ticket is complete                             | Completed   | The color              |
| The ticket is synced and its status is almost done | Almost done | The same color, softer |
| The ticket is started                              | In progress | Stripes                |
| Other tickets                                      | To do       | The background         |

## Numbers

The total is the weight of the tickets that are not cancelled. The percentage and "2 of 14 tickets" use this total.
The size of the dots uses the same scale as the other parts, so the user can compare them.
The weight of a cancelled ticket still counts in the median of its group.
If all the tickets are cancelled, there is no percentage and the view shows only the dots.

## Look

The dots use the neutral color `content-muted`. Red means an error, and the color of the chantier means work.
The dots fade, because this work goes away. The words near the bar always give the number of cancelled tickets.

- Bar: the dots come after the end of the bar, with a space.
- Donut: the dots are the last slice. A highlight or a light on this slice operates as on the other slices.
- Constellation: a hollow light goes from the chantier to the person and goes out. A line shows three of them at most.
- Constellation: the line is dotted if the person has only cancelled tickets in this chantier.

The lights do not move if the user prefers less motion.

## Storage

The table `notion_ticket_statuses` gets the column `cancelled`. It has the IDs of the statuses in JSON.
`NULL` means the first selection, as for the almost done statuses. An empty list means that no status is cancelled.
