<script lang="ts">
import { arc } from "d3-shape";
import { cubicOut } from "svelte/easing";
import { prefersReducedMotion, Tween } from "svelte/motion";
import type { Slice } from "./slices";

/** A slice of a `DonutChart`: it moves to its angles, from the top at first, and grows once active. */
type DonutSliceProps = {
  slice: Slice;
  innerRadius: number;
  outerRadius: number;
  /** An SVG paint, e.g. a color. */
  fill: string;
  isActive: boolean;
  /** Whether it gives way to the active one. */
  isFaded: boolean;
  onEnter: () => void;
  onLeave: () => void;
};
const {
  slice,
  innerRadius,
  outerRadius,
  fill,
  isActive,
  isFaded,
  onEnter,
  onLeave,
}: DonutSliceProps = $props();

/** Between two slices. */
const GAP = 2;
/** On each side, once active. */
const GROWTH = 2;
/** An empty one isn't drawn. */
const MIN_DRAWN = 0.005;

const angles = new Tween<Slice>({ start: 0, end: 0 }, { easing: cubicOut });
const growth = new Tween(0, { easing: cubicOut });
// From where they are at that moment, even if they're still moving
$effect(() => {
  const duration = prefersReducedMotion.current ? 0 : 700;
  angles.set({ start: slice.start, end: slice.end }, { duration });
});
$effect(() => {
  const duration = prefersReducedMotion.current ? 0 : 180;
  growth.set(isActive ? GROWTH : 0, { duration });
});

const isDrawn = $derived(angles.current.end - angles.current.start > MIN_DRAWN);
const pathOf = (grown: number, gap: number, cornerRadius: number) => {
  const inner = innerRadius - grown;
  const outer = outerRadius + grown;
  return arc<Slice>()
    .innerRadius(inner)
    .outerRadius(outer)
    .startAngle(({ start }) => start)
    .endAngle(({ end }) => end)
    .cornerRadius(cornerRadius)
    .padAngle(gap / Math.hypot(inner, outer))(angles.current);
};
</script>

{#if isDrawn}
  <path
    class={["slice", isFaded && "faded"]}
    d={pathOf(growth.current, GAP, 3)}
    style:fill
  />
  <!-- What's pointed at: larger, without gaps, and still while the other one grows -->
  <path
    class="target"
    d={pathOf(GROWTH, 0, 0)}
    role="presentation"
    onpointerenter={onEnter}
    onpointerleave={onLeave}
  />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .slice {
    @apply transition-opacity duration-200 motion-reduce:transition-none;
  }

  .faded {
    @apply opacity-35;
  }

  .target {
    @apply fill-transparent;
  }
</style>
