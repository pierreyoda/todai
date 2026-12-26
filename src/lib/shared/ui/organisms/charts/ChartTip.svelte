<script lang="ts">
import type { ChartDetails } from "./types";

/** The details of what's pointed at in a chart, next to it. For the eyes only: the chart tells the same otherwise. */
type ChartTipProps = {
  details: ChartDetails;
  /** What it's next to, in pixels from the top left corner of the chart. */
  x: number;
  y: number;
  /** That of the chart: it's shown on the side that has room. */
  width: number;
};
const { details, x, y, width }: ChartTipProps = $props();

const GAP = 12;
let own = $state(0);
const left = $derived.by(() => {
  const after = x + GAP;
  const place = after + own > width ? x - GAP - own : after;
  return Math.max(0, Math.min(place, width - own));
});
</script>

<div
  class="tip"
  style:left={`${left}px`}
  style:top={`${y}px`}
  bind:offsetWidth={own}
  aria-hidden="true"
>
  <span class="title">{details.title}</span>
  {#each details.lines as { text, value, color }, i (i)}
    <span class="line">
      {#if color}<span class="key" style:background={color}></span>{/if}
      {text}
      {#if value !== undefined}<span class="value">{value}</span>{/if}
    </span>
  {/each}
</div>

<style lang="postcss">
  @reference "../../theme.css";

  .tip {
    @apply pointer-events-none absolute z-raised flex w-max max-w-72 flex-col gap-0.5 rounded-xl px-3 py-2 text-small surface-overlay;
    @apply transition-opacity duration-fast starting:opacity-0;
  }

  .title {
    @apply font-medium text-content-strong;
  }

  .line {
    @apply flex items-center gap-2;
  }

  .key {
    @apply h-0.5 w-3 shrink-0 rounded-full;
  }

  .value {
    @apply ml-auto pl-3 font-medium text-content-strong tabular-nums;
  }
</style>
