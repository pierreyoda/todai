<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Space } from "../props";

/** Some content in the middle, e.g. of a page that loads or that is empty. */
type CenterProps = Omit<HTMLAttributes<HTMLDivElement>, "class" | "style"> & {
  children?: Snippet;
  axis?: "both" | "horizontal" | "vertical";
  /** Takes the height and the width that its parent leaves it: in the middle of these then. */
  fill?: boolean;
  /** Between its elements, one under the other. */
  gap?: Space;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  children,
  axis = "both",
  fill = false,
  gap = "sm",
  class: extraClass,
  ...rest
}: CenterProps = $props();
</script>

<div
  {...rest}
  class={["center", axis, fill && "fill", `gap-size-${gap}`, extraClass]}
>
  {@render children?.()}
</div>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then give it another size */
  @layer components {
    .center {
      @apply min-w-0;
    }
    .fill {
      @apply h-full w-full flex-1;
    }
  }

  .center {
    @apply flex flex-col;
  }

  .both,
  .horizontal {
    @apply items-center;
  }
  /* Safe: from its start rather than cut, if it's too high */
  .both,
  .vertical {
    justify-content: safe center;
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
