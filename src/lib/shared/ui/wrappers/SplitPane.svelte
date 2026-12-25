<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { resize } from "../behaviors/resize.svelte";
import type { Space } from "../props";

/**
 * Two contents side by side, each an element as high as the pane: in a parent of bounded height, each scrolls on its
 * own. Too narrow for both, they're one under the other, or one at a time.
 */
type SplitPaneProps = Omit<
  HTMLAttributes<HTMLDivElement>,
  "class" | "style"
> & {
  start: Snippet;
  end: Snippet;
  /** Bindable: the share of the first one, from 0 to 1. */
  ratio?: number;
  /** The one that has a fixed width, for a few fields: the other one takes the width left, whatever `ratio` is. */
  aside?: "start" | "end";
  gap?: Space;
  /** A line between them. */
  divided?: boolean;
  /** The width under which it's too narrow for both: 576, 768 and 1024px. */
  collapseBelow?: "sm" | "md" | "lg";
  /** Bindable, but only to read it: whether it's too narrow, e.g. to show the tabs that change `shown`. */
  collapsed?: boolean;
  /** Which one is shown while it's too narrow: both, one under the other, without it. */
  shown?: "start" | "end";
  /** The user can change `ratio`. */
  resizable?: boolean;
  /** Of what changes it, for screen readers. */
  resizeLabel?: string;
  /** Once the user changed it, e.g. to keep it. */
  onResized?: (ratio: number) => void;
  /** For its placement only. */
  class?: ClassValue;
};
let {
  start,
  end,
  ratio = $bindable(0.5),
  aside,
  gap = "lg",
  divided = false,
  collapseBelow,
  collapsed = $bindable(false),
  shown,
  resizable = false,
  resizeLabel = "Width of the first part",
  onResized,
  class: extraClass,
  ...rest
}: SplitPaneProps = $props();

const WIDTHS = { sm: 576, md: 768, lg: 1024 };
/** In percents. */
const LIMITS = { min: 20, max: 80, step: 5 };
/** That of the separator, which is easier to catch than its line. */
const SEPARATOR_WIDTH = 24;

/** Measured once shown: side by side until then. */
let width = $state(0);
const isNarrow = $derived(
  !!collapseBelow && width > 0 && width < WIDTHS[collapseBelow],
);
$effect(() => {
  collapsed = isNarrow;
});
const hasSeparator = $derived(resizable && !aside && !isNarrow);
</script>

<div
  bind:clientWidth={width}
  {...rest}
  class={[
    "split-pane",
    `gap-size-${gap}`,
    isNarrow ? (shown ? "single" : "stacked") : "beside",
    aside && `aside-${aside}`,
    divided && "divided",
    hasSeparator && "with-separator",
    extraClass,
  ]}
  style:--start="{ratio * 100}fr"
  style:--end="{(1 - ratio) * 100}fr"
>
  <!-- Hidden rather than removed: it keeps its state, e.g. what's being written -->
  <div class="pane" hidden={isNarrow && shown === "end"}>{@render start()}</div>
  {#if hasSeparator}
    <div
      class="separator"
      aria-label={resizeLabel}
      {@attach resize(() => ({
        ...LIMITS,
        value: ratio * 100,
        perPixel: () => 100 / Math.max(width - SEPARATOR_WIDTH, 1),
        onResize: (value) => (ratio = value / 100),
        onEnd: (value) => onResized?.(value / 100),
      }))}
    ></div>
  {/if}
  <div class="pane end" hidden={isNarrow && shown === "start"}>
    {@render end()}
  </div>
</div>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then give it another size */
  @layer components {
    .split-pane {
      @apply min-h-0 min-w-0 flex-1;
    }
  }

  .split-pane {
    --gap: 0rem;
    @apply grid gap-(--gap);
  }

  .beside,
  .single {
    @apply grid-rows-[minmax(0,1fr)];
  }
  .beside {
    grid-template-columns: minmax(0, var(--start)) minmax(0, var(--end));
    &.aside-start {
      @apply grid-cols-[15.5rem_minmax(0,1fr)];
    }
    &.aside-end {
      @apply grid-cols-[minmax(0,1fr)_15.5rem];
    }
    &.with-separator {
      @apply gap-0;
      grid-template-columns: minmax(0, var(--start)) auto minmax(0, var(--end));
    }
  }
  .single,
  .stacked {
    @apply grid-cols-[minmax(0,1fr)];
  }
  .stacked {
    @apply content-start;
  }

  .pane {
    @apply grid min-h-0 min-w-0 grid-cols-[minmax(0,1fr)] grid-rows-[minmax(0,1fr)];
    &[hidden] {
      @apply hidden;
    }
  }
  .stacked > .pane {
    @apply grid-rows-none;
  }

  .divided {
    &.beside:not(.with-separator) > .end {
      @apply border-l border-line-subtle pl-(--gap);
    }
    &.stacked > .end {
      @apply border-t border-line-subtle pt-(--gap);
    }
  }

  .separator {
    @apply relative w-6 cursor-col-resize rounded-sm focus-ring-inset;
    &::after {
      content: "";
      @apply absolute inset-y-0 left-1/2 w-px bg-line transition-colors duration-fast;
    }
    &:hover::after,
    &:active::after {
      @apply bg-line-strong;
    }
  }

  .gap-size-xs {
    --gap: --spacing(1);
  }
  .gap-size-sm {
    --gap: --spacing(2);
  }
  .gap-size-md {
    --gap: --spacing(3);
  }
  .gap-size-lg {
    --gap: --spacing(4);
  }
  .gap-size-xl {
    --gap: --spacing(6);
  }
</style>
