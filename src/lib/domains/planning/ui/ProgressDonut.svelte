<script lang="ts">
import DonutChart from "#shared/ui/organisms/charts/DonutChart.svelte";
import type { Progress, ProgressSpot } from "../model/types";
import { completedPercent } from "../model/weights";
import { progressItems } from "./progressItems";

/** What its tickets weigh once completed, almost done, in progress and to do: `ProgressLegend` tells it in words. */
type ProgressDonutProps = {
  progress: Progress;
  color: string;
  /** Bindable: the highlighted part, if any, as in its legend. */
  active?: string;
  /** The ticket to light up, if any. */
  spot?: ProgressSpot;
};
let {
  progress,
  color,
  active = $bindable(),
  spot,
}: ProgressDonutProps = $props();

const items = $derived(progressItems(progress, color));
const shown = $derived(items.find(({ key }) => key === active));
</script>

<DonutChart
  {items}
  bind:active
  spot={spot && { ...spot, key: spot.state, color }}
  emptyColor={`color-mix(in oklab, ${color} 25%, transparent)`}
  center={progress.count > 0 ? center : undefined}
/>

{#snippet center()}
  <!-- Told by the legend -->
  <span class="value" aria-hidden="true">
    {shown ? shown.value : `${completedPercent(progress)}%`}
  </span>
  <span class="label" aria-hidden="true">
    {shown ? shown.label : "completed"}
  </span>
{/snippet}

<style lang="postcss">
  @reference "tailwindcss";

  .value {
    @apply text-base/5 font-semibold text-white tabular-nums @min-[6rem]:text-[22px]/6;
  }

  /* No room for it in a small one */
  .label {
    @apply hidden text-[11px]/4 text-slate-400 @min-[6rem]:block;
  }
</style>
