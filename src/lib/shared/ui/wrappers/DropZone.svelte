<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { DragItem } from "../behaviors/dragAndDrop";
import type { DropPlacement } from "../behaviors/reorder";
import type { Space } from "../props";

export type DropZoneProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "children"
> & {
  /** The group of the `Draggable` that it receives. */
  accepts: string;
  /** `placement` tells on which side of it: only matters without a `label`. It can be the item that it contains. */
  onDrop: (item: DragItem, placement: DropPlacement) => void;
  /**
   * Makes it an area with this name, which lights up as a whole: what's dropped in it, but on none of the zones it
   * contains. Otherwise, it's a place in a list: a line shows on which side the item would go.
   */
  label?: string;
  children?: Snippet;
  as?: "div" | "li" | "section";
  /** For a list in a row, the sides are left and right. */
  orientation?: "vertical" | "horizontal";
  /** The distance between it and its neighbors: the line is in the middle. In an area, between what it contains. */
  gap?: Space;
  disabled?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import { droppable } from "../behaviors/dragAndDrop";

  /** A place that receives a `Draggable`. */
  const {
    accepts,
    onDrop,
    label,
    children,
    as = "div",
    orientation = "vertical",
    gap = label === undefined ? "none" : "sm",
    disabled = false,
    class: extraClass,
    ...rest
  }: DropZoneProps = $props();

  const isArea = $derived(label !== undefined);
</script>

<svelte:element
  this={as}
  role={isArea && as === "div" ? "group" : undefined}
  aria-label={label}
  {...rest}
  class={["zone", isArea ? "area" : "place", `gap-size-${gap}`, extraClass]}
  {@attach droppable(() => ({
    group: accepts,
    disabled,
    orientation,
    area: label,
    onDrop,
  }))}
>
  {@render children?.()}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  .zone {
    @apply relative min-w-0 scroll-m-2;
  }

  .area {
    @apply flex flex-col rounded-xl border border-dashed border-line p-2 transition-colors duration-fast;
    gap: var(--zone-gap);
    &:global(.drop-target) {
      @apply border-accent bg-accent/5;
    }
    /* As a whole, rather than the line of the library */
    &:global(.drop-before)::before,
    &:global(.drop-after)::after,
    &:global(.drop-left)::before,
    &:global(.drop-right)::after {
      @apply hidden;
    }
  }

  /* Where the item would go: a line of 2px, centered in the gap. The library draws it, only its look is here */
  .place {
    --line-offset: calc(var(--zone-gap) / -2 - 1px);
    &:global(.drop-before)::before,
    &:global(.drop-after)::after {
      @apply h-0.5 rounded-full bg-accent;
    }
    &:global(.drop-left)::before,
    &:global(.drop-right)::after {
      @apply w-0.5 rounded-full bg-accent;
    }
    &:global(.drop-before)::before {
      top: var(--line-offset);
    }
    &:global(.drop-after)::after {
      bottom: var(--line-offset);
    }
    &:global(.drop-left)::before {
      left: var(--line-offset);
    }
    &:global(.drop-right)::after {
      right: var(--line-offset);
    }
    /* Not around the dragged item itself, where dropping it changes nothing */
    &:has(:global([data-dragged]))::before,
    &:has(:global([data-dragged]))::after {
      @apply hidden;
    }
  }

  .gap-size-none {
    --zone-gap: 0px;
  }
  .gap-size-xs {
    --zone-gap: --spacing(1);
  }
  .gap-size-sm {
    --zone-gap: --spacing(2);
  }
  .gap-size-md {
    --zone-gap: --spacing(3);
  }
  .gap-size-lg {
    --zone-gap: --spacing(4);
  }
  .gap-size-xl {
    --zone-gap: --spacing(6);
  }
</style>
