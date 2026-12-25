<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { colorOf, type Size, type Tone } from "../props";
import { arcsOf, dotsOf, percentOf } from "./progress";

/** How far something is, where there's no room for a bar: a `value`, or `segments` such as the checks passed and failed. */
type ProgressRingProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style"
> & {
  value?: number;
  /** In place of a value, clockwise from the top. */
  segments?: readonly { value: number; tone: Tone }[];
  /** With a value, what's out of it, in percents of the circle: dots at its end. The value only shares the rest. */
  ghost?: number;
  /** 100 by default, or the sum of the segments. */
  max?: number;
  tone?: Tone;
  /** 12, 16, 20 and 24px. */
  size?: Size;
  /** For screen readers, e.g. "3 of 4 checks passed". Decorative without it: words next to it are then to tell the same. */
  label?: string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  value = 0,
  segments,
  ghost = 0,
  max,
  tone = "accent",
  size = "sm",
  label,
  class: extraClass,
  ...rest
}: ProgressRingProps = $props();

const total = $derived(max ?? (segments ? 0 : 100));
const items = $derived(segments ?? [{ value, tone }]);
const { start: end, dots } = $derived(dotsOf(segments ? 0 : ghost));
const arcs = $derived(
  segments
    ? arcsOf(
        segments.map(({ value }) => value),
        total,
      )
    : [{ start: 0, length: (percentOf(value, total) * end) / 100 }],
);
</script>

<!-- With segments, no value tells it all: only its label does -->
<span
  role={label ? (segments ? "img" : "progressbar") : undefined}
  aria-label={label}
  aria-valuemin={label && !segments ? 0 : undefined}
  aria-valuemax={label && !segments ? total : undefined}
  aria-valuenow={label && !segments
    ? Math.min(Math.max(value, 0), total)
    : undefined}
  aria-hidden={label ? undefined : "true"}
  {...rest}
  class={["ring-chart", size, extraClass]}
>
  <svg class="drawing" viewBox="0 0 24 24" aria-hidden="true">
    {#if end > 0}
      <circle
        class="track"
        cx="12"
        cy="12"
        r="9.5"
        pathLength="100"
        stroke-dasharray={end < 100 ? `${end} ${100 - end}` : undefined}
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
    {#each items as { tone }, i (i)}
      {#if arcs[i].length > 0}
        <circle
          class="arc"
          cx="12"
          cy="12"
          r="9.5"
          pathLength="100"
          style:stroke={colorOf({ tone })}
          stroke-dasharray={`${arcs[i].length} ${100 - arcs[i].length}`}
          stroke-dashoffset={-arcs[i].start}
        />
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

  /* From the top */
  .drawing {
    @apply size-full -rotate-90;
  }

  .track,
  .arc {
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
    @apply transition-[stroke-dasharray,stroke-dashoffset] duration-slow;
  }
</style>
