<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Space } from "../props";

/** Stays visible while what's around it scrolls. */
type StickyProps = Omit<HTMLAttributes<HTMLDivElement>, "class" | "style"> & {
  children?: Snippet;
  edge?: "top" | "bottom" | "start" | "end";
  /** Its distance to this edge. */
  offset?: Space;
  /** What it's on: opaque, since the content scrolls under it. `none` is for what has its own background. */
  surface?: "page" | "panel" | "raised" | "none";
  /** For its placement only. */
  class?: ClassValue;
};
const {
  children,
  edge = "top",
  offset = "none",
  surface = "page",
  class: extraClass,
  ...rest
}: StickyProps = $props();
</script>

<div
  {...rest}
  class={["sticky-box", edge, `offset-${offset}`, `on-${surface}`, extraClass]}
>
  {@render children?.()}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .sticky-box {
    --offset: 0rem;
    @apply sticky z-raised;
  }

  .top {
    top: var(--offset);
  }
  .bottom {
    bottom: var(--offset);
  }
  .start {
    left: var(--offset);
  }
  .end {
    right: var(--offset);
  }

  .on-page {
    @apply bg-surface-page;
  }
  .on-panel {
    @apply bg-surface-panel;
  }
  .on-raised {
    @apply bg-surface-raised;
  }

  .offset-xs {
    --offset: --spacing(1);
  }
  .offset-sm {
    --offset: --spacing(2);
  }
  .offset-md {
    --offset: --spacing(3);
  }
  .offset-lg {
    --offset: --spacing(4);
  }
  .offset-xl {
    --offset: --spacing(6);
  }
</style>
