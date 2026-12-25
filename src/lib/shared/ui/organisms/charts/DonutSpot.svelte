<script lang="ts">
import { arc } from "d3-shape";
import { untrack } from "svelte";
import { backOut } from "svelte/easing";
import { prefersReducedMotion, Spring } from "svelte/motion";
import { closestTo, type Slice } from "./slices";

/** The light on a part of a slice of a `DonutChart`: it slides around the ring when it moves. */
type DonutSpotProps = {
  slice: Slice;
  innerRadius: number;
  outerRadius: number;
  /** Any CSS color. */
  color: string;
};
const { slice, innerRadius, outerRadius, color }: DonutSpotProps = $props();

/** On each side of the ring. */
const GROWTH = 1;
const CORNER_RADIUS = 3;
/** Around the ring, for the glow not to be cut. */
const MARGIN = 16;
const extent = $derived(outerRadius + MARGIN);

const id = $props.id();
/** Goes a little too far, then settles. */
const angles = new Spring(
  untrack(() => slice),
  { stiffness: 0.12, damping: 0.6, precision: 0.001 },
);
$effect(() => {
  const target = closestTo(
    untrack(() => angles.target),
    slice,
  );
  angles.set(target, { instant: prefersReducedMotion.current });
});

const path = $derived(
  arc<Slice>()
    .innerRadius(innerRadius - GROWTH)
    .outerRadius(outerRadius + GROWTH)
    .startAngle(({ start }) => start)
    .endAngle(({ start, end }) => Math.max(start, end))
    .cornerRadius(CORNER_RADIUS)(angles.current),
);

/** Comes out of the ring, then back into it. */
const pop = (_: Element) => ({
  duration: prefersReducedMotion.current ? 0 : 260,
  easing: backOut,
  css: (t: number) =>
    `opacity: ${Math.min(1, t)}; stroke-width: ${2.5 * Math.max(t, 0)}px`,
});
</script>

<g class="spot" style:--spot-color={color} transition:pop>
  <!-- As an attribute: WebKit ignores the CSS one here -->
  <filter
    id={`${id}-glow`}
    filterUnits="userSpaceOnUse"
    x={-extent}
    y={-extent}
    width={2 * extent}
    height={2 * extent}
  >
    <feGaussianBlur stdDeviation="3.5" />
  </filter>
  <path class="glow" d={path} filter={`url(#${id}-glow)`} />
  <path class="light" d={path} />
</g>

<style lang="postcss">
  @reference "../../theme.css";

  .spot {
    @apply pointer-events-none;
    stroke-width: 2.5px;
    stroke-linejoin: round;
  }

  .light {
    fill: color-mix(in oklab, var(--spot-color), var(--color-content-on-solid) 35%);
    stroke: color-mix(in oklab, var(--spot-color), var(--color-content-on-solid) 35%);
  }

  .glow {
    animation: breathe 1.8s ease-in-out infinite;
    fill: var(--spot-color);
    stroke: var(--spot-color);
  }

  @keyframes breathe {
    50% {
      opacity: 0.45;
    }
  }
</style>
