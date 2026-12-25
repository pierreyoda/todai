<script lang="ts">
import type { ChartItem } from "./types";

/** What a chart shows, in words: pointing at an item, or focusing it, highlights it in the chart. */
type ChartLegendProps = {
  /** What it's about, for screen readers. */
  label: string;
  items: readonly ChartItem[];
  /** Bindable: the key of the highlighted item, if any. */
  active?: string;
};
let { label, items, active = $bindable() }: ChartLegendProps = $props();
</script>

<ul class="legend" aria-label={label}>
  {#each items as item (item.key)}
    {@const activate = () => (active = item.key)}
    {@const deactivate = () => (active = undefined)}
    <li>
      <button
        type="button"
        class={["item", active === item.key && "active"]}
        onpointerenter={activate}
        onpointerleave={deactivate}
        onfocus={activate}
        onblur={deactivate}
      >
        <span
          class={["key", item.fill]}
          style:--item-color={item.color}
          aria-hidden="true"
        ></span>
        <span class="value">{item.value}</span>
        {item.label}
      </button>
    </li>
  {/each}
</ul>

<style lang="postcss">
  @reference "../../theme.css";

  .legend {
    /* Aligned with what's around by its keys, not by its highlight */
    @apply -mx-2 flex flex-wrap gap-x-1.5;
  }

  .item {
    @apply flex cursor-default items-center gap-2 rounded-md px-2 py-0.5 text-body whitespace-nowrap text-content transition-colors duration-fast focus-ring-inset;
  }

  .active {
    @apply bg-fill text-content-strong;
  }

  .value {
    @apply font-semibold text-content-strong tabular-nums;
  }

  .key {
    @apply size-2.5 rounded-sm bg-(--item-color);
  }

  .striped {
    background: repeating-linear-gradient(
      -45deg,
      color-mix(in oklab, var(--item-color) 60%, transparent) 0 2px,
      color-mix(in oklab, var(--item-color) 18%, transparent) 2px 5px
    );
  }

  .dotted {
    @apply rounded-none;
    background: radial-gradient(
        circle,
        var(--item-color) 1.25px,
        transparent 1.75px
      )
      0 0 / 5px 5px;
  }
</style>
