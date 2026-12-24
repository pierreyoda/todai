<script lang="ts">
import type { Progress } from "../model/types";
import { completedPercent } from "../model/weights";
import PlanningBar from "./PlanningBar.svelte";
import PlanningBarPart from "./PlanningBarPart.svelte";
import UnweightedNote from "./UnweightedNote.svelte";

/** How far its tickets are: by weight as a bar and a percentage, then how many are completed, almost done and in progress. */
type PlanningProgressProps = {
  progress: Progress;
  /** The bar's, e.g. the chantier's: pink by default. */
  color?: string;
  /** What it's about, before the words. */
  label?: string;
  /** Whether it takes a whole line, with the words under the bar. */
  isLarge?: boolean;
};
const {
  progress,
  color,
  label,
  isLarge = false,
}: PlanningProgressProps = $props();

const { count, completedCount, almostDoneCount, startedCount } =
  $derived(progress);
</script>

<div class={["progress", isLarge && "large"]} style:--progress-color={color}>
  <PlanningBar {progress} {color} />
  <span class="words">
    {#if label}
      <span class="label">{label}</span>
    {/if}
    {#if count === 0}
      No tickets
    {:else}
      <span>
        <span class="percent">{completedPercent(progress)}%</span>
        {#if isLarge}
          completed · {completedCount} of {count} {count === 1 ? "ticket" : "tickets"}
        {:else}
          <!-- Shorter: a list has less room -->
          · {completedCount} of {count} completed
        {/if}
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
      {#if isLarge}
        <UnweightedNote {progress} />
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

  .large {
    @apply w-full flex-col items-stretch gap-2 py-1;
    --progress-width: 100%;
    --progress-height: --spacing(4);

    .words {
      @apply gap-x-5 text-sm/5;
    }
  }

  .label {
    @apply font-medium text-slate-200;
  }

  .percent {
    @apply font-medium text-slate-200;
  }

  .part {
    @apply inline-flex items-center gap-1.5 text-slate-300;
  }
</style>
