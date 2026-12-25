<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { colorOf, type Size, type Tone } from "../props";
import {
  ARC_GAP,
  arcsOf,
  dotsOf,
  type ProgressPart,
  percentOf,
  stripesOf,
} from "./progress";

/** How far something is, where there's no room for a bar: a `value`, the `parts` that a `ProgressBar` would have, or `segments` such as the checks passed and failed. */
type ProgressRingProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style"
> & {
  value?: number;
  /** In place of a value, clockwise from the top. */
  segments?: readonly { value: number; tone: Tone }[];
  /** In place of a value, clockwise from the top: told apart as in a `ProgressBar`. */
  parts?: readonly ProgressPart[];
  /** With a value or parts, what's out of it, in percents of the circle: dots at its end. They only share the rest. */
  ghost?: number;
  /** 100 by default, or the sum of the segments. */
  max?: number;
  tone?: Tone;
  /** 12, 16, 20, 24 and 32px. */
  size?: Size | "xl";
  /** For screen readers, e.g. "3 of 4 checks passed". Decorative without it: words next to it are then to tell the same. */
  label?: string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  value = 0,
  segments,
  parts,
  ghost = 0,
  max,
  tone = "accent",
  size = "sm",
  label,
  class: extraClass,
  ...rest
}: ProgressRingProps = $props();

const total = $derived(max ?? (segments ? 0 : 100));
const items = $derived(
  segments ??
    parts?.map(({ size, tone: own = tone, color, fill = "solid" }) => ({
      value: size,
      tone: own,
      color,
      fill,
    })) ?? [{ value, tone }],
);
const { start: end, dots } = $derived(dotsOf(segments ? 0 : ghost));
const arcs = $derived(
  segments || parts
    ? arcsOf(
        items.map(({ value }) => value),
        total,
      ).map(({ start, length }) => ({
        start: (start * end) / 100,
        length: (length * end) / 100,
      }))
    : [{ start: 0, length: (percentOf(value, total) * end) / 100 }],
);
/** Under a value or segments, but only after the parts: some of them would let it through. */
const track = $derived.by(() => {
  const last = parts && arcs.findLast(({ length }) => length > 0);
  if (!last) return { start: 0, length: end };
  const start = last.start + last.length + (ARC_GAP * end) / 100;
  return { start, length: Math.max(0, end - start) };
});
</script>

<!-- With several ones, no value tells it all: only its label does -->
<span
  role={label ? ((segments ?? parts) ? "img" : "progressbar") : undefined}
  aria-label={label}
  aria-valuemin={label && !(segments ?? parts) ? 0 : undefined}
  aria-valuemax={label && !(segments ?? parts) ? total : undefined}
  aria-valuenow={label && !(segments ?? parts)
    ? Math.min(Math.max(value, 0), total)
    : undefined}
  aria-hidden={label ? undefined : "true"}
  {...rest}
  class={["ring-chart", size, extraClass]}
>
  <svg class="drawing" viewBox="0 0 24 24" aria-hidden="true">
    {#if track.length > 0}
      <circle
        class="track"
        cx="12"
        cy="12"
        r="9.5"
        pathLength="100"
        stroke-dasharray={track.length < 100
          ? `${track.length} ${100 - track.length}`
          : undefined}
        stroke-dashoffset={-track.start}
      />
    {/if}
    {#each dots as { at, opacity }, i (i)}
      {@const angle = (at / 100) * 2 * Math.PI}
      <circle
        class="dot"
        cx={12 + 9.5 * Math.cos(angle)}
        cy={12 + 9.5 * Math.sin(angle)}
        r="1.4"
        {opacity}
      />
    {/each}
    {#each items as item, i (i)}
      {@const { start, length } = arcs[i]}
      {@const fill = "fill" in item ? item.fill : "solid"}
      {#if length > 0}
        <circle
          class={["arc", fill]}
          cx="12"
          cy="12"
          r="9.5"
          pathLength="100"
          style:--arc-color={colorOf(item)}
          stroke-dasharray={`${length} ${100 - length}`}
          stroke-dashoffset={-start}
        />
        {#if fill === "striped"}
          <circle
            class="stripes"
            cx="12"
            cy="12"
            r="9.5"
            pathLength="100"
            style:--arc-color={colorOf(item)}
            stroke-dasharray={stripesOf(length)}
            stroke-dashoffset={-start}
          />
        {/if}
      {/if}
    {/each}
  </svg>
</span>

<style lang="postcss">
  @reference "../theme.css";

  .ring-chart {
    @apply inline-flex size-4 shrink-0;
  }
  .xs {
    @apply size-3;
  }
  .md {
    @apply size-5;
  }
  .lg {
    @apply size-6;
  }
  .xl {
    @apply size-8;
  }

  /* From the top */
  .drawing {
    @apply size-full -rotate-90;
  }

  .track,
  .arc,
  .stripes {
    fill: none;
    stroke-width: 4;
  }
  .track {
    stroke: var(--color-line-strong);
  }
  .dot {
    @apply fill-content-muted;
  }
  .arc {
    stroke: var(--arc-color);
    @apply transition-[stroke-dasharray,stroke-dashoffset] duration-slow;
  }
  /* As in a bar */
  .soft {
    stroke: color-mix(in oklab, var(--arc-color) 55%, transparent);
  }
  .striped {
    stroke: color-mix(in oklab, var(--arc-color) 18%, transparent);
  }
  .stripes {
    stroke: color-mix(in oklab, var(--arc-color) 70%, transparent);
  }
</style>
