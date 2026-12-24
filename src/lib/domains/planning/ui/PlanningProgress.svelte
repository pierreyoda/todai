<script lang="ts">
import type { Progress } from "../model/types";
import PlanningBar from "./PlanningBar.svelte";
import PlanningBarPart from "./PlanningBarPart.svelte";

/** How many of its tickets are completed, almost done and in progress, as a bar and in words. */
type PlanningProgressProps = {
  progress: Progress;
  /** The bar's, e.g. the chantier's: pink by default. */
  color?: string;
};
const { progress, color }: PlanningProgressProps = $props();

const { count, completedCount, almostDoneCount, startedCount } =
  $derived(progress);
</script>

<div class="progress" style:--progress-color={color}>
  <PlanningBar {progress} {color} />
  <span class="words">
    {#if count === 0}
      No tickets
    {:else}
      <span>
        {completedCount} of {count} {count === 1 ? "ticket" : "tickets"} completed
      </span>
      {#if almostDoneCount > 0}
        <span class="part">
          <PlanningBarPart state="almostDone" />
          {almostDoneCount} almost done
        </span>
      {/if}
      {#if startedCount > 0}
        <span class="part">
          <PlanningBarPart state="started" />
          {startedCount} in progress
        </span>
      {/if}
    {/if}
  </span>
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .progress {
    @apply flex items-center gap-3;
    --bar-color: var(--progress-color, var(--color-pink-400));
  }

  /* On several lines where there's no room for one, e.g. in a list */
  .words {
    @apply flex min-w-0 flex-wrap gap-x-3 text-xs/5 whitespace-nowrap text-slate-400 tabular-nums;
  }

  .part {
    @apply inline-flex items-center gap-1.5 text-slate-300;
  }
</style>
