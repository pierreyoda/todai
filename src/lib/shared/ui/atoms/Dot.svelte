<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { colorOf, type Hue, type Tone } from "../props";

/** A small mark. Its name is always next to it, or in its `label`. */
type DotProps = Omit<
  HTMLAttributes<HTMLSpanElement>,
  "class" | "style" | "color"
> & {
  tone?: Tone;
  hue?: Hue;
  /** Chosen by the user, e.g. a tag's. */
  color?: string | null;
  /** 8 and 12px. */
  size?: "sm" | "md";
  /** For what's in progress. */
  pulse?: boolean;
  /** For screen readers: decorative without it. */
  label?: string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  tone,
  hue,
  color,
  size = "sm",
  pulse = false,
  label,
  class: extraClass,
  ...rest
}: DotProps = $props();
</script>

<span
  {...rest}
  class={["dot", size, pulse && "pulse", color && "outlined", extraClass]}
  style:background-color={colorOf({ tone, hue, color })}
  role={label ? "img" : undefined}
  aria-label={label}
  aria-hidden={label ? undefined : "true"}
></span>

<style lang="postcss">
  @reference "../theme.css";

  .dot {
    @apply inline-block size-2 shrink-0 rounded-full;
  }

  .md {
    @apply size-3;
  }

  /* Some colors of the user are almost those of the page */
  .outlined {
    box-shadow: 0 0 0 1px var(--color-line-strong);
  }

  .pulse {
    @apply animate-pulse;
  }
</style>
