# Design

## Decisions

| Subject                  | Decision                                                         |
| ------------------------ | ---------------------------------------------------------------- |
| Weight of a ticket       | Its estimate in points, from Notion or from the user             |
| Ticket without a weight  | The median of the other tickets of its sprint or of its chantier |
| Estimate in minutes      | As a ticket without a weight. Minutes and points do not compare  |
| Group without any weight | All its tickets count the same                                   |
| Places                   | All the bars and the donut, also Team Recap                      |

The other options for a ticket without a weight were 3 points, 1 point, and no effect at all.
With no effect, a chantier with few weights shows 0% although a part of its work is done.

## Median

- The median is the weight in the middle. With an even number of weights, it is between the two in the middle.
- It can thus be a number such as 2.5.
- One very large ticket does not move the median, but it moves an average.
- The percentage of a group can change when a different ticket of this group gets a weight.

## Group

- The page of a sprint and the list of the sprints use the median of the sprint.
- The page of a chantier and the list of the chantiers use the median of the chantier.
- "Mine" and Team Recap show some tickets of a sprint. They use the median of the whole sprint.
  A ticket thus has the same weight in each column.
- A chantier can show a different progress in Team Recap. There, its bar has the tickets of one person in one sprint.

## Calculation

`src/lib/domains/planning/model/weights.ts` has all the rules:

| Function             | Result                                                       |
| -------------------- | ------------------------------------------------------------ |
| `typicalWeight`      | The weight that a ticket without one gets                    |
| `withWeights`        | Tickets that all have a weight                               |
| `progressAmong`      | The progress of a list of tickets, as the Rust code gives it |
| `progressParts`      | The number, the weight, and the share of each part           |
| `completedPercent`   | The percentage of the completed weight, rounded down         |
| `spotAmong`          | The place of one ticket in its part                          |
| `describeUnweighted` | The text about the tickets without a weight                  |

- `PlanningBar`, `ProgressDonut`, `StatusBar`, `PlanningProgress`, and `UnweightedNote` use these functions.
- The Rust code gives `weights` in `Progress`: the number of tickets for each state and each weight.
  The numbers of tickets of a `Progress` come from the same rows, so they always agree.
- The percentage multiplies before it divides. For example, 29 of 50 gives 58%, and not 57%.

## Text

- The text continues to give numbers of tickets, because they are easy to compare with the list.
- The percentage is before them, because the bar does not agree with the numbers of tickets.
- The lists use a shorter text, for example "17% · 8 of 46 completed". The words then fit in one line in a narrow window.
- The bars of Team Recap do not get a percentage. They have no room for it.
