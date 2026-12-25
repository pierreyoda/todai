<script lang="ts">
import type { ClassValue } from "svelte/elements";
import { colorOf, type Tone } from "../props";
import type { ProgressFill } from "./progress";

/** A part of a `ProgressBar`, or its key: next to the words that tell the same. */
type ProgressBarPartProps = {
  fill?: ProgressFill;
  tone?: Tone;
  /** Chosen by the user: in place of the tone. */
  color?: string | null;
  /** In percents of its bar: a key without it. */
  width?: number;
  /** What stays bright of it, from its start: from 0 to 1, or else all of it. */
  lit?: number;
  /** Whether it gives way to another part. */
  faded?: boolean;
  onEnter?: () => void;
  onLeave?: () => void;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  fill = "solid",
  tone = "accent",
  color,
  width,
  lit = 1,
  faded = false,
  onEnter,
  onLeave,
  class: extraClass,
}: ProgressBarPartProps = $props();
</script>

<span
  class={[
    "part",
    fill,
    width === undefined && "key",
    faded && "faded",
    extraClass,
  ]}
  style:--part-color={colorOf({ tone, color })}
  style:--lit={`${lit * 100}%`}
  style:--least-lit={lit > 0 ? "4px" : "0px"}
  style:width={width === undefined ? undefined : `${width}%`}
  aria-hidden="true"
  onpointerenter={onEnter}
  onpointerleave={onLeave}
></span>

<style lang="postcss">
  @reference "../theme.css";

  /* Wide enough to be seen, even for one ticket among hundreds */
  .part {
    @apply block h-full min-w-(--min-part,--spacing(2.5)) rounded-full;
    /* Registered, for the browser to move it */
    @apply transition-[width,opacity,--lit] duration-slow;
    --lit-end: max(var(--lit), var(--least-lit));
    /* A mask only takes the opacity of its colors */
    --lit-mask: linear-gradient(
      to right,
      var(--color-surface-page) var(--lit-end),
      --alpha(var(--color-surface-page) / 25%) var(--lit-end)
    );
    mask-image: var(--lit-mask);
  }
  @property --lit {
    syntax: "<percentage>";
    inherits: false;
    initial-value: 100%;
  }

  .key {
    @apply inline-block h-1.5 w-2.5 shrink-0;
  }

  .faded {
    @apply opacity-35;
  }

  .solid {
    background: var(--part-color);
  }

  .soft {
    background: color-mix(in oklab, var(--part-color) 55%, transparent);
  }

  /* Told apart by its stripes too: whatever the color, e.g. a gray */
  .striped {
    background: repeating-linear-gradient(
      -45deg,
      color-mix(in oklab, var(--part-color) 60%, transparent) 0 2px,
      color-mix(in oklab, var(--part-color) 18%, transparent) 2px 5px
    );
  }

  /* A row of dots that vanishes, or three in a large bar */
  .dotted {
    --dot: radial-gradient(
      circle,
      var(--part-color) var(--dot-radius, 1.25px),
      transparent calc(var(--dot-radius, 1.25px) + 0.5px)
    );
    @apply rounded-none;
    /* Rounded, for no dot to be cut */
    background: var(--dot) 0 0 / var(--dot-step, 5px) var(--dot-step, 100%) round;
    &:not(.key) {
      mask-image:
        var(--lit-mask),
        linear-gradient(
          to right,
          var(--color-surface-page) 20%,
          --alpha(var(--color-surface-page) / 30%) calc(100% - 3px),
          transparent
        );
      mask-composite: intersect;
    }
  }
</style>
