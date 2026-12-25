<script lang="ts">
import type { Snippet } from "svelte";
import DonutSlice from "./DonutSlice.svelte";
import DonutSpot from "./DonutSpot.svelte";
import { slicesOf, spotIn } from "./slices";
import type { ChartItem, ChartSpot, ChartTotal } from "./types";

/**
 * How some values share their total. Only drawn, so a `ChartLegend` is to tell the same in words: they share the item
 * they highlight. As wide as `--chart-size`.
 */
type DonutChartProps = {
  /** In the order of their slices, clockwise from the top. */
  items: readonly ChartItem[];
  /** Bindable: the key of the highlighted item, if any. */
  active?: string;
  /** Lit up, if any: its item stands out. */
  spot?: ChartSpot;
  /** The ring without any value: any CSS color. */
  emptyColor?: string;
  /** In the hole: a number and what it is, or some markup. */
  center?: ChartTotal | Snippet;
};
let {
  items,
  active = $bindable(),
  spot,
  emptyColor = "var(--color-fill-strong)",
  center,
}: DonutChartProps = $props();

/** Of the drawing: it's scaled to the size of the chart. */
const SIZE = 112;
const OUTER_RADIUS = SIZE / 2 - 2;
const INNER_RADIUS = OUTER_RADIUS - 15;

const id = $props.id();
const sizes = $derived(items.map(({ value, size = value }) => size));
const slices = $derived(slicesOf(sizes));
const isEmpty = $derived(sizes.every((size) => size <= 0));
const stripesId = (key: string) => `${id}-${key}`;
const isShown = $derived(items.some(({ key }) => key === active));
const spotSlice = $derived.by(() => {
  const slice = slices[items.findIndex(({ key }) => key === spot?.key)];
  return spot && slice && slice.end > slice.start
    ? spotIn(slice, spot)
    : undefined;
});
</script>

<div class="donut">
  <svg
    class="drawing"
    viewBox={`${-SIZE / 2} ${-SIZE / 2} ${SIZE} ${SIZE}`}
    aria-hidden="true"
  >
    <defs>
      {#each items as { key, color, fill } (key)}
        {#if fill === "striped"}
          <pattern
            id={stripesId(key)}
            width="5"
            height="5"
            patternUnits="userSpaceOnUse"
            patternTransform="rotate(45)"
          >
            <rect width="2" height="5" style:fill={color} opacity="0.6" />
            <rect x="2" width="3" height="5" style:fill={color} opacity="0.18" />
          </pattern>
        {/if}
      {/each}
    </defs>
    {#if isEmpty}
      <circle
        class="empty"
        r={(INNER_RADIUS + OUTER_RADIUS) / 2}
        stroke-width={OUTER_RADIUS - INNER_RADIUS}
        style:stroke={emptyColor}
      />
    {/if}
    {#each items as { key, color, fill, lit }, i (key)}
      <DonutSlice
        slice={slices[i]}
        innerRadius={INNER_RADIUS}
        outerRadius={OUTER_RADIUS}
        fill={fill === "striped" ? `url(#${stripesId(key)})` : color}
        dotted={fill === "dotted"}
        {lit}
        isActive={active === key}
        isFaded={(isShown || !!spotSlice) &&
          active !== key &&
          spot?.key !== key}
        onEnter={() => (active = key)}
        onLeave={() => (active = undefined)}
      />
    {/each}
    {#if spot && spotSlice}
      <DonutSpot
        slice={spotSlice}
        innerRadius={INNER_RADIUS}
        outerRadius={OUTER_RADIUS}
        color={spot.color}
      />
    {/if}
  </svg>
  {#if center}
    <div class="center">
      {#if typeof center === "function"}
        {@render center()}
      {:else}
        <!-- Told by the legend -->
        <span class="value" aria-hidden="true">{center.value}</span>
        <span class="label" aria-hidden="true">{center.label}</span>
      {/if}
    </div>
  {/if}
</div>

<style lang="postcss">
  @reference "../../theme.css";

  .donut {
    /* A container, so that what's in the center fits its size */
    @apply @container relative size-(--chart-size,--spacing(28)) shrink-0;
  }

  .drawing {
    @apply size-full overflow-visible;
  }

  .empty {
    @apply fill-none;
  }

  .center {
    @apply pointer-events-none absolute inset-0 flex flex-col items-center justify-center text-center;
  }

  .value {
    @apply text-control font-semibold text-content-strong tabular-nums @min-[6rem]:text-heading;
  }

  /* No room for it in a small one */
  .label {
    @apply hidden text-caption text-content-muted @min-[6rem]:block;
  }
</style>
