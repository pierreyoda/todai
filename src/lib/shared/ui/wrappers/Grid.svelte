<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Space } from "../props";

/** Elements in columns of the same width. */
type GridProps = Omit<HTMLAttributes<HTMLElement>, "class" | "style"> & {
  children?: Snippet;
  as?: "div" | "section" | "ul" | "ol";
  /** How many. With `minColumn`, at most. */
  columns?: number;
  /** As many columns as there is room for, of at least 160, 240 or 320px. */
  minColumn?: "sm" | "md" | "lg";
  gap?: Space;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  children,
  as = "div",
  columns,
  minColumn,
  gap = "md",
  class: extraClass,
  ...rest
}: GridProps = $props();
</script>

<svelte:element
  this={as}
  {...rest}
  class={[
    "grid-box",
    `gap-size-${gap}`,
    minColumn && ["fluid", `min-${minColumn}`],
    extraClass,
  ]}
  style:--columns={columns}
>
  {@render children?.()}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  .grid-box {
    --gap: 0rem;
    @apply grid min-w-0 gap-(--gap);
    grid-template-columns: repeat(var(--columns, 1), minmax(0, 1fr));
  }

  /* Never narrower than the share of a column if their number is limited, nor wider than the grid */
  .fluid {
    --share: calc(
      (100% - (var(--columns, 100) - 1) * var(--gap)) / var(--columns, 100)
    );
    grid-template-columns: repeat(
      auto-fill,
      minmax(min(100%, max(var(--min), var(--share))), 1fr)
    );
  }
  .min-sm {
    --min: 10rem;
  }
  .min-md {
    --min: 15rem;
  }
  .min-lg {
    --min: 20rem;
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
