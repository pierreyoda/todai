<script lang="ts">
import type { ClassValue } from "svelte/elements";
import BarList from "#shared/ui/organisms/charts/BarList.svelte";
import { formatDays, statusTimes } from "../model/statuses";
import type { PlanningChart } from "../model/types";
import ChartCard from "./ChartCard.svelte";

/** How long the completed tickets usually were in each status. */
type StatusTimesCardProps = {
  chart: PlanningChart;
  color: string;
  class?: ClassValue;
};
const { chart, color, class: extraClass }: StatusTimesCardProps = $props();

const { rows, completedCount, isKnown, summary } = $derived(statusTimes(chart));
const bars = $derived(
  rows.map(({ status, median, count }) => ({
    key: status.id,
    label: status.name,
    detail: `${count} of ${completedCount}`,
    value: median ?? 0,
    text: median === null ? "Not enough tickets" : formatDays(median),
    missing: median === null,
    color,
  })),
);
</script>

<ChartCard
  title="Usual time in each status"
  {summary}
  notes={isKnown
    ? ["Median of the completed tickets that have its date, until their next date, weekends included"]
    : ["It takes 5 completed tickets with a date, in two statuses or more"]}
  numbers={isKnown
    ? {
        columns: ["Status", "Usual time", "Completed tickets"],
        rows: bars.map(({ key, label, text, detail }) => ({
          key,
          cells: [label, text, detail],
        })),
      }
    : null}
  class={extraClass}
>
  <BarList label="Usual time in each status" items={bars} />
</ChartCard>
