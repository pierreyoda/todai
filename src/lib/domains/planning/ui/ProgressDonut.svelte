<script lang="ts">
import DonutChart from "#shared/ui/organisms/charts/DonutChart.svelte";
import type { Progress, ProgressSpot } from "../model/types";
import { completedPercent, type LitShares } from "../model/weights";
import { progressItems } from "./progressItems";

/** What its tickets weigh once completed, almost done, in progress and to do: `ProgressLegend` tells it in words. */
type ProgressDonutProps = {
  progress: Progress;
  color: string;
  /** Bindable: the highlighted part, if any, as in its legend. */
  active?: string;
  /** What stays bright of each part, if only some of its tickets are shown. */
  lit?: LitShares;
  /** The ticket to light up, if any. */
  spot?: ProgressSpot;
};
let {
  progress,
  color,
  active = $bindable(),
  lit,
  spot,
}: ProgressDonutProps = $props();

const items = $derived(progressItems(progress, color, lit));
const shown = $derived(items.find(({ key }) => key === active));
</script>

<DonutChart
  {items}
  bind:active
  spot={spot && { ...spot, key: spot.state, color }}
  emptyColor={`color-mix(in oklab, ${color} 25%, transparent)`}
  center={progress.count > 0
    ? (shown ?? { value: `${completedPercent(progress)}%`, label: "completed" })
    : undefined}
/>
