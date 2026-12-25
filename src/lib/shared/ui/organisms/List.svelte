<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Content, Space } from "../props";

/** The native attributes go to the list itself. */
export type ListProps<Item> = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "children"
> & {
  /** What it lists, each drawn by `item`. */
  items?: readonly Item[];
  /** A row: a `ListItem`, or another `li`. */
  item?: Snippet<[item: Item, index: number]>;
  /** What identifies an item: its `id` by default, or itself without one. */
  itemKey?: (item: Item) => unknown;
  /** Its rows, if they don't all come from `items`: before those that do. */
  children?: Snippet;
  /** Told in its place without items. */
  empty?: Content;
  /** Its name for screen readers, unless a title is its `aria-labelledby`. */
  label?: string;
  /** Lines between its rows, rather than a distance. */
  divided?: boolean;
  /** Puts it in a box. */
  framed?: boolean;
  gap?: Space;
  /** Whether its order matters. */
  ordered?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLElement;
};
</script>

<script lang="ts" generics="Item">
  import Text from "../atoms/Text.svelte";

  /** A vertical list of `ListItem`. */
  let {
    items,
    item: row,
    itemKey = (item) =>
      typeof item === "object" && item && "id" in item ? item.id : item,
    children,
    empty,
    label,
    divided = false,
    framed = false,
    gap = "none",
    ordered = false,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: ListProps<Item> = $props();
</script>

{#if empty && items?.length === 0 && !children}
  <div class={["empty", framed && "framed", extraClass]}>
    {#if typeof empty === "string"}
      <Text level="muted">{empty}</Text>
    {:else}
      {@render empty()}
    {/if}
  </div>
{:else}
  <!-- Its role is given again: WebKit takes it from the lists without markers -->
  <svelte:element
    this={ordered ? "ol" : "ul"}
    bind:this={ref}
    role="list"
    aria-label={label}
    {...rest}
    class={[
      "list",
      `gap-size-${gap}`,
      divided && "divided",
      framed && "framed",
      extraClass,
    ]}
  >
    {@render children?.()}
    {#if row}
      {#each items ?? [] as item, index (itemKey(item))}
        {@render row(item, index)}
      {/each}
    {/if}
  </svelte:element>
{/if}

<style lang="postcss">
  @reference "../theme.css";

  .list {
    @apply flex min-w-0 flex-col;
    /* Not that of the list around it */
    --list-item-radius: var(--radius-lg);
  }

  .framed {
    @apply rounded-lg border border-line bg-fill-subtle;
  }
  .list.framed:not(.divided) {
    @apply p-1;
    --list-item-radius: var(--radius-md);
  }

  .gap-size-xs {
    @apply gap-1;
  }
  .gap-size-sm {
    @apply gap-2;
  }
  .gap-size-md {
    @apply gap-3;
  }
  .gap-size-lg {
    @apply gap-4;
  }
  .gap-size-xl {
    @apply gap-6;
  }

  .divided {
    --list-item-radius: 0;
    > :global(:not(:last-child)) {
      @apply border-b border-line-subtle;
    }
    /* The background of its first and last rows follows its corners */
    &.framed {
      > :global(:first-child) {
        --list-item-radius: calc(var(--radius-lg) - 1px) calc(var(--radius-lg) - 1px) 0 0;
      }
      > :global(:last-child) {
        --list-item-radius: 0 0 calc(var(--radius-lg) - 1px) calc(var(--radius-lg) - 1px);
      }
      > :global(:only-child) {
        --list-item-radius: calc(var(--radius-lg) - 1px);
      }
    }
  }

  .empty {
    @apply px-3 py-1.5;
  }
</style>
