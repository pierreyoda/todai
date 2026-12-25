<script lang="ts" module>
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Content, Tone } from "../props";

export type Description = {
  /** Its label by default, if it's a text. */
  key?: string;
  label: Content;
  value: Content;
  /** What the color of its value means. */
  tone?: Tone;
};
</script>

<script lang="ts">
  import { colorOf } from "../props";

  /** Pairs of a name and a value. */
  type DescriptionListProps = Omit<
    HTMLAttributes<HTMLDListElement>,
    "class" | "style"
  > & {
    items: readonly Description[];
    /**
     * `horizontal` has the names in a column, and the values in another. `vertical` has each value under its name.
     * `inline` has the pairs one after the other, on as many lines as needed.
     */
    orientation?: "horizontal" | "vertical" | "inline";
    /** The width of the names: that of the longest by default, or 88 and 120px to align several lists. */
    labelWidth?: "auto" | "sm" | "md";
    /** With a line between the pairs, which touches both sides: in a popover or a card without padding. */
    divided?: boolean;
    /** For technical values. */
    mono?: boolean;
    /** For its placement only. */
    class?: ClassValue;
  };
  const {
    items,
    orientation = "horizontal",
    labelWidth = "auto",
    divided = false,
    mono = false,
    class: extraClass,
    ...rest
  }: DescriptionListProps = $props();
</script>

{#snippet content(it: Content)}
  {#if typeof it === "string"}{it}{:else}{@render it()}{/if}
{/snippet}

<dl
  {...rest}
  class={[
    "list",
    orientation,
    `label-${labelWidth}`,
    divided && "divided",
    extraClass,
  ]}
>
  {#each items as { key, label, value, tone }, index (key ?? (typeof label === "string" ? label : index))}
    <div class="pair">
      <dt>{@render content(label)}</dt>
      <dd
        class={[mono && "mono"]}
        style:color={tone ? colorOf({ tone }) : undefined}
      >
        {@render content(value)}
      </dd>
    </div>
  {/each}
</dl>

<style lang="postcss">
  @reference "../theme.css";

  .list {
    @apply min-w-0 text-body;
  }

  dt {
    @apply text-small text-content-muted;
  }

  dd {
    @apply min-w-0 wrap-anywhere text-content-strong;
  }

  .mono {
    @apply font-mono text-small;
  }

  .horizontal {
    @apply grid gap-x-3 gap-y-1;
    grid-template-columns: fit-content(40%) minmax(0, 1fr);

    &.label-sm {
      grid-template-columns: 5.5rem minmax(0, 1fr);
    }
    &.label-md {
      grid-template-columns: 7.5rem minmax(0, 1fr);
    }

    .pair {
      @apply col-span-full grid grid-cols-subgrid items-baseline;
    }
  }

  .vertical {
    @apply flex flex-col gap-3;
  }

  .inline {
    @apply flex flex-wrap gap-x-6 gap-y-1;

    .pair {
      @apply flex min-w-0 items-baseline gap-2;
    }
    dt {
      @apply shrink-0;
    }
  }

  .divided {
    @apply gap-y-0;

    .pair {
      @apply px-3 py-2;
      &:not(:first-child) {
        @apply border-t border-line-subtle;
      }
    }
  }
</style>
