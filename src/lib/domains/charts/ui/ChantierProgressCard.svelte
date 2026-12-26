<script lang="ts">
import type { ClassValue } from "svelte/elements";
import { formatWeek, startOfDay } from "#core/time";
import type { Chantier } from "#domains/planning";
import LineChart from "#shared/ui/organisms/charts/LineChart.svelte";
import { chantierProgress } from "../model/chantierProgress";
import type { Scope } from "../model/scope";
import type { PlanningChart } from "../model/types";
import { formatNumber } from "../model/words";
import ChartCard from "./ChartCard.svelte";
import { linesOf, numbersOf, pointsOf } from "./progressLines";

/** What was completed in each week of a chantier, next to its scope, and when it's likely completed. */
type ChantierProgressCardProps = {
  chart: PlanningChart;
  scope: Scope;
  chantier: Chantier;
  color: string;
  class?: ClassValue;
};
const {
  chart,
  scope,
  chantier,
  color,
  class: extraClass,
}: ChantierProgressCardProps = $props();

const progress = $derived(
  chantierProgress(chart, scope, chantier.notion?.page?.dueDay ?? null),
);
const shown = $derived(progress.chart);
const range = $derived.by(() => {
  const { early, late } = progress.forecast ?? {};
  const last = shown?.points.at(-1);
  return early && late && last
    ? {
        from: startOfDay(early).getTime(),
        to: startOfDay(late).getTime(),
        value: last.scope,
        label: formatWeek({ start: early, end: late }),
      }
    : null;
});
</script>

<ChartCard
  title="Progress"
  summary={progress.summary}
  notes={[progress.total, progress.note, progress.estimateNote]}
  numbers={shown && numbersOf(shown, "Week")}
  class={extraClass}
>
  {#if shown}
    <LineChart
      label={`Completed ${shown.unit} by week`}
      from={shown.from}
      to={shown.to}
      points={pointsOf(shown, color)}
      lines={linesOf(shown, color)}
      ticks={shown.ticks}
      mark={progress.due}
      {range}
      format={formatNumber}
    />
  {/if}
</ChartCard>
