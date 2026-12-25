<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";

/** A title. Its level in the page and its look are independent. */
type HeadingProps = Omit<HTMLAttributes<HTMLHeadingElement>, "class"> & {
  children: Snippet;
  level: 1 | 2 | 3 | 4 | 5 | 6;
  /** `caption` is in small capitals, for sections and tables. */
  size?: "caption" | "control" | "title" | "heading";
  truncate?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLElement;
};
let {
  children,
  level,
  size = level === 1 ? "heading" : level === 2 ? "title" : "control",
  truncate = false,
  class: extraClass,
  ref = $bindable(),
  ...rest
}: HeadingProps = $props();
</script>

<svelte:element
  this={`h${level}`}
  bind:this={ref}
  {...rest}
  class={["heading", size, truncate && "truncated", extraClass]}
>
  {@render children()}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  .heading {
    @apply font-semibold text-content-strong;
  }

  .caption {
    @apply text-caption tracking-wider text-content-muted uppercase;
  }
  .control {
    @apply text-control;
  }
  .title {
    @apply text-title;
  }
  /* The one of a page: a class of its own, since `heading` is the base */
  .heading:not(.caption, .control, .title) {
    @apply text-heading;
  }

  .truncated {
    @apply min-w-0 truncate;
  }

  /* After a change of page, the focus goes to its title: a mark on a text that can't be used would only distract */
  .heading[tabindex="-1"]:focus-visible {
    @apply outline-none;
  }
</style>
