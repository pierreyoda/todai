<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Space } from "../props";

export type PageProps = Omit<
  HTMLAttributes<HTMLDivElement>,
  "class" | "style"
> & {
  children?: Snippet;
  /** The largest one of its content, then in the middle: 576, 768 and 1024px. */
  width?: "sm" | "md" | "lg" | "full";
  padding?: Space;
  /** Between the elements of its content. */
  gap?: Space;
  /** Scrolls as a whole. Otherwise its content is as high as the page, and what's in it scrolls on its own. */
  scroll?: boolean;
  /**
   * For a page that scrolls: its content is only higher than the page if it can't shrink, e.g. with a table that scrolls
   * on its own as long as there is room for it.
   */
  fill?: boolean;
  /** Of the area that scrolls, for screen readers: needed if the page may have no control. */
  label?: string;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLDivElement;
};
</script>

<script lang="ts">
  import ScrollArea from "./ScrollArea.svelte";

  /**
   * The content of a route: takes the width left by the side panel, and scrolls on its own. A column, so that an element
   * can take the height left (e.g. `Center` with `fill`).
   */
  let {
    children,
    width = "full",
    padding = "lg",
    gap = "lg",
    scroll = true,
    fill = false,
    label,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: PageProps = $props();
</script>

{#snippet content()}
  <div
    class={[
      "content",
      width,
      `padding-${padding}`,
      `gap-size-${gap}`,
      (fill || !scroll) && "fill",
      !scroll && "fixed-height",
    ]}
  >
    {@render children?.()}
  </div>
{/snippet}

{#if scroll}
  <ScrollArea bind:ref {label} {...rest} class={["h-full min-w-0 flex-1", extraClass]}>
    {@render content()}
  </ScrollArea>
{:else}
  <div bind:this={ref} {...rest} class={["h-full min-w-0 flex-1", extraClass]}>
    {@render content()}
  </div>
{/if}

<style lang="postcss">
  @reference "../theme.css";

  .content {
    --page-padding: 0rem;
    @apply mx-auto flex min-h-full w-full flex-col p-(--page-padding);
  }

  .fill {
    @apply h-full;
  }
  .fixed-height {
    @apply min-h-0;
  }

  /* Without its padding */
  .sm {
    max-width: calc(36rem + 2 * var(--page-padding));
  }
  .md {
    max-width: calc(48rem + 2 * var(--page-padding));
  }
  .lg {
    max-width: calc(64rem + 2 * var(--page-padding));
  }

  .padding-xs {
    --page-padding: --spacing(1);
  }
  .padding-sm {
    --page-padding: --spacing(2);
  }
  .padding-md {
    --page-padding: --spacing(3);
  }
  .padding-lg {
    --page-padding: --spacing(4);
  }
  .padding-xl {
    --page-padding: --spacing(6);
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
</style>
