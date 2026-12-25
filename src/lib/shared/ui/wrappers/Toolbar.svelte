<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Space } from "../props";

/** A row of actions, on several lines if it's too long. Tab moves between them. */
type ToolbarProps = Omit<HTMLAttributes<HTMLDivElement>, "class" | "style"> & {
  /** What its actions are about, for screen readers. */
  label: string;
  /** On the left. */
  start?: Snippet;
  /** After those, taking the width left. */
  children?: Snippet;
  /** On the right. */
  end?: Snippet;
  gap?: Space;
  /** Opaque, with an outline that doesn't change its size: while it stays over what scrolls under it. */
  raised?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  label,
  start,
  children,
  end,
  gap = "sm",
  raised = false,
  class: extraClass,
  ...rest
}: ToolbarProps = $props();
</script>

<!-- Not a `toolbar`: this role promises that the arrows move between its actions -->
<div
  role="group"
  aria-label={label}
  {...rest}
  class={["toolbar", `gap-size-${gap}`, raised && "raised", extraClass]}
>
  {#if start}
    <div class="part">{@render start()}</div>
  {/if}
  {#if children}
    <div class="part middle">{@render children()}</div>
  {/if}
  {#if end}
    <div class="part end">{@render end()}</div>
  {/if}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .toolbar {
    @apply flex min-w-0 shrink-0 flex-wrap items-center;
  }

  .raised {
    @apply rounded-lg bg-surface-raised;
    box-shadow:
      0 0 0 1px var(--color-line-strong),
      var(--shadow-overlay);
  }

  .part {
    @apply flex min-w-0 flex-wrap items-center gap-[inherit];
  }

  .middle {
    @apply flex-1;
  }

  .end {
    @apply ml-auto;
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
