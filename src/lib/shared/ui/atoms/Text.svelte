<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Tone } from "../props";

/** Any text that isn't a title: the native attributes go to its element. */
export type TextProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "color"
> & {
  children: Snippet;
  /** A paragraph, unless it's in the flow of another element. */
  as?: "p" | "span" | "strong" | "em" | "time";
  /** `control` is for what's on one line, next to a control: with a taller line. */
  size?: "caption" | "small" | "body" | "control";
  level?: "strong" | "default" | "muted";
  /** What its color means: in place of the level. */
  tone?: Exclude<Tone, "neutral">;
  weight?: "regular" | "medium" | "semibold";
  align?: "start" | "center" | "end";
  /** On one line, cut with an ellipsis: with its whole text in a tooltip, if it matters. */
  truncate?: boolean;
  /** Cut with an ellipsis after this number of lines. */
  lines?: number;
  /** For dates, durations and counts: digits of the same width. */
  tabular?: boolean;
  /** Completed or deleted. */
  struck?: boolean;
  /** Keeps its line breaks. */
  preserve?: boolean;
  /** For a `time`. */
  datetime?: string;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  const {
    children,
    as = "p",
    size = "body",
    level = "default",
    tone,
    weight = as === "strong" ? "semibold" : undefined,
    align,
    truncate = false,
    lines,
    tabular = false,
    struck = false,
    preserve = false,
    class: extraClass,
    ...rest
  }: TextProps = $props();
</script>

<svelte:element
  this={as}
  {...rest}
  class={[
    "text",
    size,
    `level-${level}`,
    tone,
    weight,
    align && `align-${align}`,
    truncate && "truncated",
    lines && "clamped",
    tabular && "tabular",
    struck && "struck",
    preserve && "preserve",
    extraClass,
  ]}
  style:--lines={lines}
>
  {@render children()}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  .text {
    @apply text-content;
  }

  .caption {
    @apply text-caption;
  }
  .small {
    @apply text-small;
  }
  .body {
    @apply text-body;
  }
  .control {
    @apply text-control;
  }

  .level-strong {
    @apply text-content-strong;
  }
  .level-muted {
    @apply text-content-muted;
  }

  .accent {
    @apply text-accent;
  }
  .info {
    @apply text-info;
  }
  .success {
    @apply text-success;
  }
  .warning {
    @apply text-warning;
  }
  .danger {
    @apply text-danger;
  }

  .regular {
    @apply font-normal;
  }
  .medium {
    @apply font-medium;
  }
  .semibold {
    @apply font-semibold;
  }

  .align-center {
    @apply text-center;
  }
  .align-end {
    @apply text-right;
  }

  .truncated {
    @apply min-w-0 truncate;
    /* Its own box, for it to be cut within that of another text */
    &:not(p) {
      @apply inline-block max-w-full align-bottom;
    }
  }

  .clamped {
    @apply min-w-0 overflow-hidden;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: var(--lines);
    line-clamp: var(--lines);
  }

  .tabular {
    @apply tabular-nums;
  }

  .struck {
    @apply line-through;
  }

  .preserve {
    @apply whitespace-pre-wrap;
  }
</style>
