<script lang="ts">
import type { Progress } from "../model/types";

/** How many of its tickets are completed, as a bar and in words. */
type PlanningProgressProps = {
  progress: Progress;
  /** The bar's, e.g. the chantier's: pink by default. */
  color?: string;
};
const { progress, color }: PlanningProgressProps = $props();

const { count, completedCount } = $derived(progress);
const percent = $derived(count > 0 ? (completedCount / count) * 100 : 0);
</script>

<div class="progress" style:--progress-color={color}>
  <!-- The words tell it -->
  <span class="track" aria-hidden="true">
    <span class="bar" style:width="{percent}%"></span>
  </span>
  <span class="words">
    {#if count === 0}
      No tickets
    {:else}
      {completedCount} of {count} {count === 1 ? "ticket" : "tickets"} completed
    {/if}
  </span>
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .progress {
    @apply flex items-center gap-3;
  }

  .track {
    @apply h-1.5 w-32 shrink-0 overflow-hidden rounded-full bg-white/10;
  }

  .bar {
    @apply block h-full rounded-full bg-(--progress-color,var(--color-pink-400));
    @apply transition-[width] duration-300 motion-reduce:transition-none;
  }

  .words {
    @apply text-xs/5 whitespace-nowrap text-slate-400 tabular-nums;
  }
</style>
