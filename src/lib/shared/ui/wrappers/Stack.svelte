<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Space } from "../props";

/** Elements in a column. */
type StackProps = Omit<HTMLAttributes<HTMLElement>, "class" | "style"> & {
  children?: Snippet;
  as?: "div" | "section" | "ul" | "ol" | "li" | "form" | "main" | "nav";
  gap?: Space;
  align?: "start" | "center" | "end" | "stretch";
  /** For its placement only. */
  class?: ClassValue;
};
const {
  children,
  as = "div",
  gap = "sm",
  align = "stretch",
  class: extraClass,
  ...rest
}: StackProps = $props();
</script>

<svelte:element
  this={as}
  {...rest}
  class={[
    "in-column",
    `gap-size-${gap}`,
    `align-${align}`,
    extraClass,
  ]}
>
  {@render children?.()}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer, so that a placement class can replace it, e.g. `hidden` */
  @layer components {
    .in-column {
      @apply flex min-w-0 flex-col;
    }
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

  .align-start {
    @apply items-start;
  }
  .align-center {
    @apply items-center;
  }
  .align-end {
    @apply items-end;
  }
</style>
