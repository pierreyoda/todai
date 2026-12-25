<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";

/** The actions of a form, a card or a modal: the main one is the last. Tab moves between them. */
type ButtonGroupProps = Omit<
  HTMLAttributes<HTMLDivElement>,
  "class" | "style"
> & {
  children: Snippet;
  /** Side by side as a single control, for actions of the same kind. */
  attached?: boolean;
  /** `between` puts the first one at the start, and the last one at the end. */
  align?: "start" | "center" | "end" | "between";
  /** One under the other, as wide as the group. */
  stacked?: boolean;
  /** What they're about, for screen readers. */
  label?: string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  children,
  attached = false,
  align = "start",
  stacked = false,
  label,
  class: extraClass,
  ...rest
}: ButtonGroupProps = $props();
</script>

<div
  role={label ? "group" : undefined}
  aria-label={label}
  {...rest}
  class={[
    "buttons",
    `align-${align}`,
    attached ? "attached" : "apart",
    stacked && "stacked",
    extraClass,
  ]}
>
  {@render children()}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .buttons {
    @apply flex min-w-0 items-center;
  }

  .apart {
    @apply flex-wrap gap-2;
  }

  .align-center {
    @apply justify-center;
  }
  .align-end {
    @apply justify-end;
  }
  .align-between {
    @apply justify-between;
  }

  .stacked {
    @apply flex-col flex-nowrap items-stretch;
  }

  /* A single border between two of them, and round corners only at the ends. What a button says to screen readers
     (e.g. `ConfirmButton`) is beside it. */
  .buttons.attached:not(.stacked) {
    > :global(*:not(:first-child)) {
      @apply -ml-px rounded-l-none;
    }
    > :global(*:has(~ :not([role="status"]))) {
      @apply rounded-r-none;
    }
  }
  .buttons.attached.stacked {
    > :global(*:not(:first-child)) {
      @apply -mt-px rounded-t-none;
    }
    > :global(*:has(~ :not([role="status"]))) {
      @apply rounded-b-none;
    }
  }

  /* Its outline and its border over those of its neighbors */
  .attached > :global(*:is(:hover, :focus-visible)) {
    @apply relative z-raised;
  }
</style>
