# Design

## Decisions

1. The donut is beside the title. The user selected this layout from three mockups.
2. `d3-shape` calculates the shapes, and Svelte draws and animates them.
3. The numbers are always visible, because small differences are difficult to see on a donut.

## Library

| Library              | Reason                                                                |
| -------------------- | --------------------------------------------------------------------- |
| `d3-shape`           | Selected. It is small, and the styles stay in Svelte and Tailwind.    |
| TanStack Charts 1.6  | Not selected. It draws its own SVG, and it is much larger.            |
| LayerChart 2.17      | Not selected. Its pie does not animate the changes between the parts. |
| ECharts and Chart.js | Not selected. They are larger, and they do not use Svelte components. |

Only the shared chart components import `d3-shape`. A different library can replace it without a change to the pages.
If the application needs charts with axes, examine TanStack Charts first.

## Components

The shared components are in `src/lib/shared/ui/charts/`. They do not know what a ticket is.

| File                 | Function                                                                |
| -------------------- | ----------------------------------------------------------------------- |
| `DonutChart.svelte`  | Draws a list of items as a donut, with a snippet in the center          |
| `DonutSlice.svelte`  | Draws one part, and animates its angles and its highlight               |
| `DonutSpot.svelte`   | Draws the light on one ticket, and moves it along the ring              |
| `ChartLegend.svelte` | Shows the items as buttons, with their colors and their numbers         |
| `slices.ts`          | Calculates the angles of the items. It has unit tests.                  |
| `types.ts`           | Defines an item: its key, its label, its value, its color, and its fill |

The fill of an item is plain or striped.
`DonutChart` and `ChartLegend` share the key of the active item, which the parent component binds.

The planning domain has more parts:

- `ProgressDonut.svelte` shows the `Progress` of a chantier as a donut, with the percentage in the center.
- `ProgressLegend.svelte` shows the numbers and the total. It is a separate component, because it is under the title.
- `progressItems.ts` changes a `Progress` into items for the two components.
- `model/weights.ts` gives the parts of a `Progress` in their order, and the percentage. `PlanningBar` uses the parts too.

`ChantierHeader` shows the two components and keeps the active part. `PlanningHeader` gets a place on its left for the donut.
`PlanningProgress` does not change, because the sprints use it.

## Layout

- The donut is 112 pixels wide. The title, the buttons, the numbers, and the values from Notion are on its right.
- The notices and the description stay below, on the full width.
- If the header is narrower than 640 pixels, the donut is 72 pixels wide. Its center then shows only the percentage.
- In this narrow header, the buttons are below the title. Otherwise, the title has no room.
- The donut replaces the color square before the title, because it has the same color.
- A chantier without tickets keeps a visible color: its empty ring uses a soft version of the color.

## Parts

| Part        | Fill                            |
| ----------- | ------------------------------- |
| Completed   | The color of the chantier       |
| Almost done | The same color, softer          |
| In progress | Stripes of the same color       |
| To do       | A neutral color, as the bar has |

- The parts start at the top and go clockwise, in the order of the table.
- A part has an angle of 8 degrees or more. The larger parts give the difference.
- A part without tickets has no shape. Its number stays visible as 0, so that the numbers do not move.
- One part that has all the tickets is a full ring without a gap.

## Light on a ticket

- The light has the color of the chantier, mixed with white, and a soft glow. The bars of Team Recap have the same light.
- Each ticket has a share of its part, in proportion to its weight (see the change `ticket-weights`). The light has an angle of 8 degrees or more, but stays in the part.
- `createPointedTicket` finds the ticket under the pointer or the focus. It listens on the element around the tickets.
  A ticket that moves away from the pointer does not send an event. A listener on each ticket is thus not sufficient.
- Between two tickets, the light stays on the last one. It thus does not blink.
- `PlanningPage` gives the place of the ticket to the header. Only the header of a chantier uses it.
- The center keeps the percentage. A number that changes for each ticket would distract the user.

## Percentage

The percentage is the weight of the completed tickets divided by the weight of all the tickets, rounded down.
The change `ticket-weights` gives the rules for the weights.
Thus the donut shows 100% only when all the tickets are complete.

## Animation

- The parts open from the top when the page opens.
- When a number changes, the parts move from their current angles to the new ones.
- A new change during an animation starts from the angles that are visible at that moment.
- If the system asks for reduced motion, the changes are immediate.

## Accessibility

- The donut is hidden from screen readers. The legend gives the same information as text.
- Each item of the legend is a button. The keyboard focus highlights its part, as the pointer does.
- The colors and the stripes are never the only information: each part has its name and its number.
