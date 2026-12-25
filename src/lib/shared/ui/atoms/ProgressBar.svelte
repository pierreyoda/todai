<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { colorOf, type Tone } from "../props";
import ProgressBarPart from "./ProgressBarPart.svelte";
import ProgressBarSpot from "./ProgressBarSpot.svelte";
import {
  MIN_SPOT,
  type ProgressPart,
  type ProgressSpot,
  percentOf,
  spotExtent,
} from "./progress";

/** How far something is: a `value`, or the `parts` of several things that aren't as far. As wide as its container. */
type ProgressBarProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "color"
> & {
  value?: number;
  /** In place of a value, from the closest to the end: what they leave of `max` is still to do. */
  parts?: readonly ProgressPart[];
  /** 100 by default, or the sum of the parts. */
  max?: number;
  tone?: Tone;
  /** Chosen by the user, e.g. a chantier's: in place of the tone. */
  color?: string | null;
  /** Heights of 4, 6 and 16px. */
  size?: "sm" | "md" | "lg";
  /** For screen readers, e.g. "Tasks done". Decorative without it: words next to it are then to tell the same. */
  label?: string;
  /** One of the things of its parts to light up, if any: its part stands out. */
  spot?: ProgressSpot;
  /** Bindable: the key of the part that stands out, if any, as in a chart. */
  active?: string;
  /** Whether pointing at a part makes it the active one. */
  hoverable?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
let {
  value = 0,
  parts,
  max,
  tone = "accent",
  color,
  size = "md",
  label,
  spot,
  active = $bindable(),
  hoverable = false,
  class: extraClass,
  ...rest
}: ProgressBarProps = $props();

const total = $derived(
  max ?? parts?.reduce((sum, part) => sum + part.size, 0) ?? 100,
);
const shown = $derived(
  (parts ?? [{ key: "value", size: value } as ProgressPart]).filter(
    (part) => part.size > 0,
  ),
);
const colors = $derived({ tone, color });
/** The part that stands out: none if it isn't there, except for a spot among what's left. */
const main = $derived(
  spot?.key ?? shown.find(({ key }) => key === active)?.key,
);
const spotColor = $derived.by(() => {
  const part = shown.find(({ key }) => key === spot?.key);
  return colorOf(part?.color || part?.tone ? part : colors);
});

/** Between the parts, in pixels. */
const GAP = 2;

let track: HTMLElement;
let place = $state<{ left: number; width: number }>();

/** Measured, as the parts have a minimum width. */
const placeOf = (spot: ProgressSpot) => {
  const part = track.children[shown.findIndex(({ key }) => key === spot.key)];
  let start = 0;
  let end = track.offsetWidth;
  if (part instanceof HTMLElement) {
    start = part.offsetLeft;
    end = start + part.offsetWidth;
  } else if (track.lastElementChild instanceof HTMLElement) {
    // Among those left, after all the parts
    const last = track.lastElementChild;
    start = Math.min(last.offsetLeft + last.offsetWidth + GAP, end - MIN_SPOT);
  }
  return spotExtent({ start, end }, spot);
};
const measure = () => {
  place = spot && placeOf(spot);
};

$effect(measure);
// The parts move with the size of the bar, and until the end of their own transition
$effect(() => {
  if (!spot) return;
  const observer = new ResizeObserver(measure);
  for (const element of [track, ...track.children]) observer.observe(element);
  return () => observer.disconnect();
});
</script>

<!-- With parts, no value tells it all: only its label does -->
<span
  role={label ? (parts ? "img" : "progressbar") : undefined}
  aria-label={label}
  aria-valuemin={label && !parts ? 0 : undefined}
  aria-valuemax={label && !parts ? total : undefined}
  aria-valuenow={label && !parts
    ? Math.min(Math.max(value, 0), total)
    : undefined}
  aria-hidden={label ? undefined : "true"}
  {...rest}
  class={["bar", size, extraClass]}
>
  <span class="track" bind:this={track}>
    {#each shown as part (part.key)}
      <ProgressBarPart
        fill={part.fill}
        {...part.color || part.tone
          ? { tone: part.tone, color: part.color }
          : colors}
        width={percentOf(part.size, total)}
        lit={part.lit}
        faded={main !== undefined && main !== part.key}
        onEnter={hoverable ? () => (active = part.key) : undefined}
        onLeave={hoverable ? () => (active = undefined) : undefined}
      />
    {/each}
  </span>
  {#if place}
    <ProgressBarSpot {...place} color={spotColor} />
  {/if}
</span>

<style lang="postcss">
  @reference "../theme.css";

  .bar {
    @apply relative block;
  }
  /* In a layer: a class on it can then give it another width */
  @layer components {
    .bar {
      @apply w-full shrink-0;
    }
  }

  .track {
    @apply flex h-1.5 gap-0.5 overflow-hidden rounded-full bg-fill-strong;
    .sm & {
      @apply h-1;
      --min-part: --spacing(1);
    }
    .lg & {
      @apply h-4;
    }
  }
</style>
