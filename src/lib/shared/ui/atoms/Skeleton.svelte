<script lang="ts">
import type { ClassValue } from "svelte/elements";

/** The place of a content that loads: decorative, so words are to tell that it does. */
type SkeletonProps = {
  /** A `text` is thinner than a line, a `dot` is as an icon or a mark, a `block` is as high as it's told to. */
  shape?: "text" | "dot" | "block";
  /** In percents of its container, e.g. to vary the lines of a list: all of it by default. */
  width?: number;
  /** Without its animation: for the drawing of what's missing, rather than on its way. */
  still?: boolean;
  /** For its placement only: its size too. */
  class?: ClassValue;
};
const {
  shape = "text",
  width,
  still = false,
  class: extraClass,
}: SkeletonProps = $props();
</script>

<span
  class={["skeleton", shape, !still && "pulse", extraClass]}
  style:width={width === undefined ? undefined : `${width}%`}
  aria-hidden="true"
></span>

<style lang="postcss">
  @reference "../theme.css";

  .skeleton {
    @apply block rounded-full bg-fill-strong;
  }

  .pulse {
    @apply animate-pulse;
  }

  .block {
    @apply rounded-lg;
  }

  /* In a layer: a class on it can then give it another size */
  @layer components {
    .text {
      @apply h-2 w-full;
    }
    .dot {
      @apply size-2.5 shrink-0;
    }
    .block {
      @apply h-16 w-full;
    }
  }
</style>
