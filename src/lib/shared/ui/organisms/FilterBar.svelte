<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";

/** The native attributes go to the bar itself. */
export type FilterBarProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "children"
> & {
  /** What it filters, for screen readers. */
  label: string;
  /** A `SearchField`. */
  search?: Snippet;
  /** What the user picks the filters and the order with. */
  filters?: Snippet;
  /** The filters in use, as `Chip`s that remove them. */
  applied?: Snippet;
  /** Removes all the filters at once: only given while there's something to remove. */
  onClear?: () => void;
  clearLabel?: string;
  /** At its end, e.g. the state of what's listed. */
  end?: Snippet;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import Button from "../atoms/Button.svelte";

  /** The search and the filters above a list. */
  const {
    label,
    search,
    filters,
    applied,
    onClear,
    clearLabel = "Clear filters",
    end,
    class: extraClass,
    ...rest
  }: FilterBarProps = $props();

  let bar = $state<HTMLElement>();
  const clear = () => {
    onClear?.();
    // The button is about to disappear, with the focus
    bar?.querySelector("input")?.focus();
  };
</script>

<div
  bind:this={bar}
  {...rest}
  class={["filter-bar", extraClass]}
  role="search"
  aria-label={label}
>
  {#if search}
    <div class="search">{@render search()}</div>
  {/if}
  {@render filters?.()}
  {@render applied?.()}
  {#if onClear}
    <Button variant="ghost" size="sm" onclick={clear}>{clearLabel}</Button>
  {/if}
  {#if end}
    <div class="end">{@render end()}</div>
  {/if}
</div>

<style lang="postcss">
  @reference "../theme.css";

  /* On several lines if it's too narrow, rather than cut */
  .filter-bar {
    @apply flex min-w-0 flex-wrap items-center gap-2;
  }

  .search {
    @apply w-full max-w-xs min-w-40 flex-1;
  }

  .end {
    @apply ml-auto flex shrink-0 items-center gap-2;
  }
</style>
