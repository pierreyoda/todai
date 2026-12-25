<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { colorOf, type Hue, type IconComponent, type Tone } from "../props";
import Icon from "./Icon.svelte";

/** A state, or a category, in one or two words. */
type BadgeProps = Omit<
  HTMLAttributes<HTMLSpanElement>,
  "class" | "style" | "color"
> & {
  children: Snippet;
  tone?: Tone;
  /** In place of a tone, for a category of another tool. */
  hue?: Hue;
  /** `plain` only has the color of its text, e.g. in a chip or in a sentence. `solid` is for what matters the most. */
  variant?: "tinted" | "outline" | "solid" | "plain";
  /** Heights of 20 and 22px. */
  size?: "sm" | "md";
  /** A mark of its color before its words. */
  dot?: boolean;
  icon?: IconComponent;
  /** Gives way when there's no room for it: cut with an ellipsis. */
  truncate?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  children,
  tone = "neutral",
  hue,
  variant = "tinted",
  size = "md",
  dot = false,
  icon,
  truncate = false,
  class: extraClass,
  ...rest
}: BadgeProps = $props();

const isNeutral = $derived(tone === "neutral" && !hue);
</script>

<span
  {...rest}
  class={[
    "badge",
    variant === "outline" ? "outlined" : variant,
    size,
    isNeutral && "neutral",
    !hue && (tone === "accent" || tone === "danger") && `is-${tone}`,
    truncate && "truncated",
    extraClass,
  ]}
  style:--badge-color={colorOf({ tone, hue })}
>
  {#if dot}<span class="dot" aria-hidden="true"></span>{/if}
  {#if icon}<Icon {icon} size="xs" />{/if}
  <span class="words">{@render children()}</span>
</span>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then place it otherwise */
  @layer components {
    .badge {
      @apply inline-flex max-w-full shrink-0;
    }
    .truncated {
      @apply min-w-0 shrink;
    }
  }

  .badge {
    @apply items-center gap-1.5 rounded-md text-small font-semibold whitespace-nowrap;
    color: var(--badge-color);
  }

  .sm {
    @apply h-5 gap-1 px-1.5;
  }
  .md {
    @apply h-5.5 px-2;
  }

  .tinted,
  .outlined {
    @apply border;
    border-color: color-mix(in oklab, var(--badge-color) 30%, transparent);
  }
  /* 8% rather than 10%: the accent stays readable in a card too */
  .tinted {
    background-color: color-mix(in oklab, var(--badge-color) 8%, transparent);
  }

  .neutral {
    &.tinted,
    &.outlined,
    &.plain {
      @apply border-line text-content;
    }
    &.tinted {
      @apply bg-fill;
    }
  }

  /* On a color of the text, the one of the page is as readable as the color on the page */
  .solid {
    @apply text-surface-page;
    background-color: var(--badge-color);
    &.is-accent {
      @apply bg-accent-solid text-content-on-solid;
    }
    &.is-danger {
      @apply bg-danger-solid text-content-on-solid;
    }
  }

  .plain {
    @apply h-auto px-0 font-medium;
  }

  .words {
    @apply min-w-0 truncate;
  }

  .dot {
    @apply size-1.5 shrink-0 rounded-full bg-current;
  }
</style>
