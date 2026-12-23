<script lang="ts">
import type { Progress } from "../model/types";

/** How many of its tickets are completed, and in progress if asked, as a bar and in words. */
type PlanningProgressProps = {
  progress: Progress & {
    /** Those in progress, if they're to be told: striped in the bar, after the completed ones. */
    startedCount?: number;
  };
  /** The bar's, e.g. the chantier's: pink by default. */
  color?: string;
};
const { progress, color }: PlanningProgressProps = $props();

const { count, completedCount, startedCount = 0 } = $derived(progress);
const percentOf = (part: number) => (count > 0 ? (part / count) * 100 : 0);
</script>

<div class="progress" style:--progress-color={color}>
  <!-- The words tell it -->
  <span class="track" aria-hidden="true">
    <span class="bar" style:width="{percentOf(completedCount)}%"></span>
    {#if startedCount > 0}
      <span
        class={["bar started", completedCount > 0 && "after"]}
        style:width="{percentOf(startedCount)}%"
      ></span>
    {/if}
  </span>
  <span class="words">
    {#if count === 0}
      No tickets
    {:else}
      <span>
        {completedCount} of {count} {count === 1 ? "ticket" : "tickets"} completed
      </span>
      {#if startedCount > 0}
        <span class="started-words">
          <span class="key started" aria-hidden="true"></span>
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

  .track {
    @apply flex h-1.5 w-(--progress-width,--spacing(32)) shrink-0 overflow-hidden rounded-full bg-white/10;
  }

  .bar {
    @apply block h-full rounded-full bg-(--bar-color);
    @apply transition-[width] duration-300 motion-reduce:transition-none;
  }

  /* The same color toned down, told apart from the completed ones by its stripes too: whatever the color, e.g. a gray */
  .started {
    background: repeating-linear-gradient(
      -45deg,
      --alpha(var(--bar-color) / 70%) 0 3px,
      --alpha(var(--bar-color) / 30%) 3px 6px
    );
  }

  /* Even for one ticket among hundreds */
  .bar.started {
    @apply min-w-2.5 shrink-0;
    &.after {
      @apply ml-0.5;
    }
  }

  /* On two lines where there's no room for one, e.g. in a list */
  .words {
    @apply flex min-w-0 flex-wrap gap-x-3 text-xs/5 whitespace-nowrap text-slate-400 tabular-nums;
  }

  .started-words {
    @apply inline-flex items-center gap-1.5 text-slate-300;
  }

  .key {
    @apply h-1.5 w-2.5 shrink-0 rounded-full;
  }
</style>
