<script lang="ts">
import type { ClassValue } from "svelte/elements";
import type { Sprint } from "#domains/planning";
import LineChart from "#shared/ui/organisms/charts/LineChart.svelte";
import type { Scope } from "../model/scope";
import { sprintProgress } from "../model/sprintProgress";
import type { PlanningChart } from "../model/types";
import { formatNumber } from "../model/words";
import ChartCard from "./ChartCard.svelte";
import { linesOf, numbersOf, pointsOf } from "./progressLines";

/** What was completed on each day of a sprint, next to its scope and to an even pace. */
type SprintProgressCardProps = {
  chart: PlanningChart;
  scope: Scope;
  sprint: Sprint;
  color: string;
  class?: ClassValue;
};
const {
  chart,
  scope,
  sprint,
  color,
  class: extraClass,
}: SprintProgressCardProps = $props();

const progress = $derived(sprintProgress(chart, scope, sprint));
const shown = $derived(progress.chart);
</script>

<ChartCard
  title="Progress"
  summary={progress.summary}
  notes={[progress.scopeNote, progress.estimateNote]}
  numbers={progress.state === "future" ? null : numbersOf(shown, "Day")}
  class={extraClass}
>
  <LineChart
    label={`Completed ${shown.unit} by day`}
    from={shown.from}
    to={shown.to}
    points={pointsOf(shown, color)}
    lines={linesOf(shown, color)}
    ticks={shown.ticks}
    bands={shown.bands}
    reference={{ label: "Even pace", path: shown.pace }}
    format={formatNumber}
  />
</ChartCard>
