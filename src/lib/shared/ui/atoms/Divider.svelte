<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";

/** A line between two contents. */
type DividerProps = Omit<HTMLAttributes<HTMLElement>, "class" | "style"> & {
  /** A `vertical` one is as high as its row, unless it's given a height. */
  orientation?: "horizontal" | "vertical";
  strength?: "subtle" | "default";
  /** In the middle of a horizontal line. */
  label?: string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  orientation = "horizontal",
  strength = "default",
  label,
  class: extraClass,
  ...rest
}: DividerProps = $props();
</script>

{#if label && orientation === "horizontal"}
  <!-- Named too: the content of a separator isn't read -->
  <div
    role="separator"
    aria-label={label}
    {...rest}
    class={["labelled", strength, extraClass]}
  >
    <span class="label">{label}</span>
  </div>
{:else if orientation === "vertical"}
  <!-- Not an `<hr>`, whose height is reset to 0 -->
  <div
    role="separator"
    aria-orientation="vertical"
    {...rest}
    class={["line", orientation, strength, extraClass]}
  ></div>
{:else}
  <hr {...rest} class={["line", orientation, strength, extraClass]} />
{/if}

<style lang="postcss">
  @reference "../theme.css";

  /* Borders rather than backgrounds: they stay in forced colors */
  .line,
  .labelled::before,
  .labelled::after {
    @apply border-0 border-line;
  }
  .subtle,
  .subtle::before,
  .subtle::after {
    @apply border-line-subtle;
  }

  /* In a layer: a class on it can then give it another height */
  @layer components {
    .vertical {
      @apply shrink-0 self-stretch;
    }
  }

  .horizontal {
    @apply h-0 border-t;
  }

  .vertical {
    @apply w-0 border-l;
  }

  .labelled {
    @apply flex items-center gap-3;
    &::before,
    &::after {
      @apply h-0 min-w-4 flex-1 border-t;
      content: "";
    }
  }

  .label {
    @apply min-w-0 truncate text-small text-content-muted;
  }
</style>
