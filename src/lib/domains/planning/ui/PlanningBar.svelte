<script lang="ts">
import type { Progress } from "../model/types";
import PlanningBarPart from "./PlanningBarPart.svelte";

/**
 * A bar of the completed tickets, then of those almost done, then of those in progress: words next to it are to tell the
 * same. As wide as `--progress-width`.
 */
type PlanningBarProps = {
  progress: Progress;
  /** Pink by default. */
  color?: string;
};
const { progress, color }: PlanningBarProps = $props();

const parts = $derived(
  (
    [
      ["completed", progress.completedCount],
      ["almostDone", progress.almostDoneCount],
      ["started", progress.startedCount],
    ] as const
  ).filter(([, count]) => count > 0),
);
</script>

<span class="track" style:--progress-color={color} aria-hidden="true">
  {#each parts as [state, count] (state)}
    <PlanningBarPart {state} width={(count / progress.count) * 100} />
  {/each}
</span>

<style lang="postcss">
  @reference "tailwindcss";

  .track {
    @apply flex h-1.5 w-(--progress-width,--spacing(32)) shrink-0 gap-0.5 overflow-hidden rounded-full bg-white/10;
    --bar-color: var(--progress-color, var(--color-pink-400));
  }
</style>
