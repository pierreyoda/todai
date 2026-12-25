<script lang="ts">
import { arc } from "d3-shape";
import { untrack } from "svelte";
import { cubicOut } from "svelte/easing";
import { prefersReducedMotion, Tween } from "svelte/motion";
import { dotsIn, litOf, type Slice } from "./slices";

/** A slice of a `DonutChart`: it moves to its angles, from the top at first, and grows once active. */
type DonutSliceProps = {
  slice: Slice;
  innerRadius: number;
  outerRadius: number;
  /** An SVG paint, e.g. a color. */
  fill: string;
  /** In dots that fade out, rather than whole. */
  dotted?: boolean;
  /** What stays bright of it, from its start: from 0 to 1, or else all of it. */
  lit?: number;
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
  dotted = false,
  lit,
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

const light = new Tween(untrack(() => lit) ?? 1, { easing: cubicOut });
$effect(() => {
  light.set(lit ?? 1, { duration: prefersReducedMotion.current ? 0 : 300 });
});
const isPartlyLit = $derived(lit !== undefined || light.current < 1);
const litSlice = $derived(litOf(angles.current, light.current));

/** Of the dots, and between two of them. */
const DOT = { radius: 1.5, step: 5 };
const dots = $derived(
  dotted
    ? dotsIn(angles.current, {
        inner: innerRadius - growth.current,
        outer: outerRadius + growth.current,
        step: DOT.step,
      })
    : [],
);

const isDrawn = $derived(angles.current.end - angles.current.start > MIN_DRAWN);
const pathOf = (
  drawn: Slice,
  grown: number,
  gap: number,
  cornerRadius: number,
) => {
  const inner = innerRadius - grown;
  const outer = outerRadius + grown;
  return arc<Slice>()
    .innerRadius(inner)
    .outerRadius(outer)
    .startAngle(({ start }) => start)
    .endAngle(({ end }) => end)
    .cornerRadius(cornerRadius)
    .padAngle(gap / Math.hypot(inner, outer))(drawn);
};
</script>

{#if isDrawn}
  {#if dotted}
    <g class={["slice", isFaded && "faded"]} style:fill>
      {#each dots as { x, y, angle, opacity }, i (i)}
        <circle
          class={["slice", isPartlyLit && angle > litSlice.end && "unlit"]}
          cx={x}
          cy={y}
          r={DOT.radius + growth.current / 10}
          fill-opacity={opacity}
        />
      {/each}
    </g>
  {:else}
    <path
      class={["slice", isPartlyLit ? "unlit" : isFaded && "faded"]}
      d={pathOf(angles.current, growth.current, GAP, 3)}
      style:fill
    />
  {/if}
  {#if !dotted && isPartlyLit && litSlice.end - litSlice.start > MIN_DRAWN}
    <path
      class={["slice", isFaded && "faded"]}
      d={pathOf(litSlice, growth.current, GAP, 3)}
      style:fill
    />
  {/if}
  <!-- What's pointed at: larger, without gaps, and still while the other one grows -->
  <path
    class="target"
    d={pathOf(angles.current, GROWTH, 0, 0)}
    role="presentation"
    onpointerenter={onEnter}
    onpointerleave={onLeave}
  />
{/if}

<style lang="postcss">
  @reference "../../theme.css";

  .slice {
    @apply transition-opacity duration-normal;
  }

  .faded {
    @apply opacity-35;
  }

  .unlit {
    @apply opacity-25;
  }

  .target {
    @apply fill-transparent;
  }
</style>
