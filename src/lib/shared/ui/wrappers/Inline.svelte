<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Space } from "../props";

/** Elements in a row. */
type InlineProps = Omit<HTMLAttributes<HTMLElement>, "class" | "style"> & {
  children?: Snippet;
  as?:
    | "div"
    | "span"
    | "section"
    | "ul"
    | "ol"
    | "li"
    | "header"
    | "footer"
    | "nav";
  gap?: Space;
  align?: "start" | "center" | "end" | "stretch" | "baseline";
  justify?: "start" | "center" | "end" | "between";
  /** Continues on the next line when it's too long. */
  wrap?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  children,
  as = "div",
  gap = "sm",
  align = "center",
  justify = "start",
  wrap = false,
  class: extraClass,
  ...rest
}: InlineProps = $props();
</script>

<svelte:element
  this={as}
  {...rest}
  class={[
    "in-row",
    `gap-size-${gap}`,
    `align-${align}`,
    `justify-to-${justify}`,
    wrap && "wrap",
    extraClass,
  ]}
>
  {@render children?.()}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer, so that a placement class can replace it, e.g. `hidden` */
  @layer components {
    .in-row {
      @apply flex min-w-0;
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
  .align-baseline {
    @apply items-baseline;
  }

  .justify-to-center {
    @apply justify-center;
  }
  .justify-to-end {
    @apply justify-end;
  }
  .justify-to-between {
    @apply justify-between;
  }

  .wrap {
    @apply flex-wrap;
  }
</style>
