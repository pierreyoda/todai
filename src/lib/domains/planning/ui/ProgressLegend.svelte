<script lang="ts">
import ChartLegend from "#shared/ui/organisms/charts/ChartLegend.svelte";
import type { Progress } from "../model/types";
import { progressItems } from "./progressItems";
import UnweightedNote from "./UnweightedNote.svelte";

/** The parts of a `ProgressDonut`, in words. */
type ProgressLegendProps = {
  progress: Progress;
  color: string;
  /** Bindable: the highlighted part, if any, as in the donut. */
  active?: string;
};
let { progress, color, active = $bindable() }: ProgressLegendProps = $props();
</script>

<div class="progress">
  {#if progress.count > 0}
    <ChartLegend
      label="Progress"
      items={progressItems(progress, color)}
      bind:active
    />
    <span class="total">
      {progress.count} {progress.count === 1 ? "ticket" : "tickets"}
    </span>
    <UnweightedNote {progress} />
  {:else}
    <span class="total">No tickets</span>
  {/if}
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .progress {
    @apply flex flex-wrap items-center gap-x-5;
  }

  .total {
    @apply text-sm/6 whitespace-nowrap text-slate-400 tabular-nums;
  }
</style>
