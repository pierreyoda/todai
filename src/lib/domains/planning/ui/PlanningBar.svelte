<script lang="ts">
import type { Progress, ProgressSpot } from "../model/types";
import PlanningBarPart from "./PlanningBarPart.svelte";
import PlanningBarSpot from "./PlanningBarSpot.svelte";

/**
 * A bar of the completed tickets, then of those almost done, then of those in progress: words next to it are to tell the
 * same. As wide as `--progress-width`, and as high as `--progress-height`.
 */
type PlanningBarProps = {
  progress: Progress;
  /** Pink by default. */
  color?: string;
  /** The ticket to light up, if any. */
  spot?: ProgressSpot;
};
const { progress, color, spot }: PlanningBarProps = $props();

const parts = $derived(
  (
    [
      ["completed", progress.completedCount],
      ["almostDone", progress.almostDoneCount],
      ["started", progress.startedCount],
    ] as const
  ).filter(([, count]) => count > 0),
);

/** Between the parts, in pixels. */
const GAP = 2;
/** For a ticket among many. */
const MIN_SPOT = 6;

let track: HTMLElement;
let place = $state<{ left: number; width: number }>();

/** Measured, as the parts have a minimum width. */
const placeOf = ({ state, index, count }: ProgressSpot) => {
  const part = track.children[parts.findIndex(([it]) => it === state)];
  let start = 0;
  let end = track.offsetWidth;
  if (part instanceof HTMLElement) {
    start = part.offsetLeft;
    end = start + part.offsetWidth;
  } else if (track.lastElementChild instanceof HTMLElement) {
    // Among those left, after all the parts
    const last = track.lastElementChild;
    start = Math.min(last.offsetLeft + last.offsetWidth + GAP, end - MIN_SPOT);
  }
  const width = Math.max((end - start) / count, MIN_SPOT);
  const middle = start + ((index + 0.5) / count) * (end - start);
  const left = Math.min(Math.max(middle - width / 2, start), end - width);
  return { left, width };
};

$effect(() => {
  place = spot && placeOf(spot);
});
</script>

<span class="bar" style:--progress-color={color} aria-hidden="true">
  <span class="track" bind:this={track}>
    {#each parts as [state, count] (state)}
      <PlanningBarPart
        {state}
        width={(count / progress.count) * 100}
        isFaded={!!spot && spot.state !== state}
      />
    {/each}
  </span>
  {#if place}
    <PlanningBarSpot {...place} />
  {/if}
</span>

<style lang="postcss">
  @reference "tailwindcss";

  .bar {
    @apply relative block w-(--progress-width,--spacing(32)) shrink-0;
    --bar-color: var(--progress-color, var(--color-pink-400));
  }

  .track {
    @apply flex h-(--progress-height,--spacing(1.5)) gap-0.5 overflow-hidden rounded-full bg-white/10;
  }
</style>
