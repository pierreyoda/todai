<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";

/** Columns side by side, each a `KanbanColumn`: scrolls in the size that its parent leaves it. */
type KanbanBoardProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "children"
> & {
  children: Snippet;
  /** What it shows, for screen readers. */
  label: string;
  /**
   * `fill` shares its width between its columns, which are as tall as it: for a small, known number of them. `fixed` gives
   * each one the same width, and the height of its cards.
   */
  columns?: "fill" | "fixed";
  /** For its placement only. */
  class?: ClassValue;
};
const {
  children,
  label,
  columns = "fill",
  class: extraClass,
  ...rest
}: KanbanBoardProps = $props();
</script>

<section
  aria-label={label}
  {...rest}
  class={["board", columns, extraClass]}
>
  {@render children()}
</section>

<style lang="postcss">
  @reference "../theme.css";

  .board {
    /* Relative: what's hidden in its cards for screen readers stays in it, rather than making the page scroll */
    @apply relative grid min-h-0 min-w-0 flex-1 grid-flow-col gap-3 overflow-auto overscroll-contain;
  }

  .fill {
    /* Never narrower than a card */
    @apply auto-cols-[minmax(--spacing(60),1fr)];
  }

  .fixed {
    @apply auto-cols-[--spacing(68)] items-start;
  }
</style>
