<script lang="ts">
import type { UUID } from "node:crypto";
import type { ClassValue } from "svelte/elements";
import DotPlot from "#shared/ui/organisms/charts/DotPlot.svelte";
import type { ChartDotRow } from "#shared/ui/organisms/charts/types.ts";
import { LONG_STAY, type StatusRow, statusDays } from "../model/statuses";
import type { ChartTicket, PlanningChart } from "../model/types";
import { countOf } from "../model/words";
import ChartCard from "./ChartCard.svelte";

/** For how many days each ticket in progress has been in its status: a click on one opens it. */
type StatusDaysCardProps = {
  chart: PlanningChart;
  now: Date;
  onOpen: (id: UUID) => void;
  class?: ClassValue;
};
const { chart, now, onOpen, class: extraClass }: StatusDaysCardProps = $props();

/** Of the axis, in days: as far as the oldest ticket within these. */
const MIN_END = 30;
const MAX_END = 60;

const { rows, summary, note } = $derived(statusDays(chart, now));
const end = $derived(
  Math.min(
    MAX_END,
    Math.max(
      MIN_END,
      ...rows.flatMap(({ tickets }) => tickets.map(({ days }) => days)),
    ),
  ),
);
const whoOf = ({ notionId, people }: ChartTicket) =>
  [notionId, people.join(", ")].filter(Boolean).join(" · ");
const placeOf = ({ status, label }: StatusRow, days: number) =>
  `${countOf(days, "day")} in ${status ? `“${label}”` : "progress"}`;

const dots = $derived(
  rows.map(
    (row): ChartDotRow => ({
      key: row.key,
      label: row.label,
      dots: row.tickets.map(({ ticket, days, isLong }) => {
        const who = whoOf(ticket);
        return {
          key: ticket.id,
          value: days,
          tone: isLong ? "warning" : "neutral",
          details: {
            title: ticket.title,
            lines: [
              ...(who ? [{ text: who }] : []),
              { text: placeOf(row, days) },
            ],
          },
        };
      }),
    }),
  ),
);
const numbers = $derived(
  rows.length === 0
    ? null
    : {
        columns: ["Ticket", "People", "Status", "Days"],
        textColumns: 3,
        rows: rows.flatMap((row) =>
          row.tickets.toReversed().map(({ ticket, days }) => ({
            key: ticket.id,
            cells: [
              ticket.notionId
                ? `${ticket.notionId} ${ticket.title}`
                : ticket.title,
              ticket.people.join(", "),
              row.label,
              String(days),
            ],
          })),
        ),
      },
);
</script>

<ChartCard
  title="Days in the current status"
  {summary}
  notes={[note]}
  {numbers}
  class={extraClass}
>
  <DotPlot
    label="Tickets by days in their status"
    rows={dots}
    max={end}
    unit="days"
    shadedFrom={LONG_STAY}
    onOpen={(key) => onOpen(key as UUID)}
  />
</ChartCard>
