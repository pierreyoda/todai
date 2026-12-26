<script lang="ts">
import type { ClassValue } from "svelte/elements";
import Dot from "../../atoms/Dot.svelte";
import Link from "../../atoms/Link.svelte";
import ProgressBar from "../../atoms/ProgressBar.svelte";
import VisuallyHidden from "../../atoms/VisuallyHidden.svelte";
import { tooltip } from "../../behaviors/tooltip";
import type { ChartBar } from "./types";

/** How some things compare: a bar for each, with its name and its value in words. */
type BarListProps = {
  /** What it's about, for screen readers. */
  label: string;
  items: readonly ChartBar[];
  /** For its placement only. */
  class?: ClassValue;
};
const { label, items, class: extraClass }: BarListProps = $props();

const max = $derived(Math.max(...items.map(({ value }) => value), 0));
const widthOf = (value: number) => `${max > 0 ? (100 * value) / max : 0}%`;
</script>

<ul class={["bars", extraClass]} aria-label={label}>
  {#each items as item (item.key)}
    <li class="item">
      <span class="name">
        <span class="label">
          {#if item.swatch}<Dot color={item.color} />{/if}
          {#if item.href}
            <Link href={item.href} tone="neutral" truncate>{item.label}</Link>
          {:else}
            <span class="text">{item.label}</span>
          {/if}
        </span>
        {#if item.detail}<span class="detail">{item.detail}</span>{/if}
      </span>
      {#if item.missing}
        <span class="missing">{item.text}</span>
      {:else}
        <span class="track">
          <span
            class="bar"
            style:width={widthOf(item.value)}
            {@attach item.description
              ? tooltip(item.description, { side: "top" })
              : undefined}
          >
            {#if item.parts}
              <ProgressBar
                parts={item.parts}
                max={item.value}
                color={item.color}
                size="lg"
              />
            {:else}
              <span class="plain" style:background={item.color}></span>
            {/if}
          </span>
        </span>
        <span class="value">{item.text}</span>
      {/if}
      {#if item.description}
        <VisuallyHidden>{item.description}</VisuallyHidden>
      {/if}
    </li>
  {/each}
</ul>

<style lang="postcss">
  @reference "../../theme.css";

  .bars {
    @apply @container flex min-w-0 flex-col gap-2.5;
  }

  .item {
    @apply relative grid grid-cols-[minmax(0,6.5rem)_minmax(0,1fr)_auto] items-center gap-3 text-body @min-[28rem]:grid-cols-[minmax(0,10.5rem)_minmax(0,1fr)_auto];
  }

  .name {
    @apply flex min-w-0 flex-col;
  }
  .label {
    @apply flex min-w-0 items-center gap-2 text-content-strong;
  }
  .text {
    @apply truncate;
  }
  .detail {
    @apply text-small text-content-muted tabular-nums;
  }

  .track {
    @apply min-w-0;
  }
  .bar {
    /* The smallest one is still there */
    @apply block min-w-3 transition-[width] duration-slow;
  }
  .plain {
    /* Its start is on the axis: only its end is rounded */
    @apply block h-4 rounded-r-sm;
  }

  .value {
    @apply min-w-14 text-right text-small font-medium text-content-strong tabular-nums;
  }

  .missing {
    @apply col-span-2 text-small text-content-muted;
  }
</style>
