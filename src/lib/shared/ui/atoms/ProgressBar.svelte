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
  /** What's out of it, e.g. cancelled: on its own after the bar, on the same scale. Alone if `max` is 0. */
  aside?: ProgressPart;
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
  aside,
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
  spot?.key ??
    [...shown, ...(aside ? [aside] : [])].find(({ key }) => key === active)
      ?.key,
);
const isAside = $derived(aside !== undefined && spot?.key === aside.key);
const colorsOf = ({ tone, color }: ProgressPart) =>
  color || tone ? { tone, color } : colors;
const spotColor = $derived.by(() => {
  const part = isAside ? aside : shown.find(({ key }) => key === spot?.key);
  return colorOf(part ? colorsOf(part) : colors);
});

/** Between the parts, in pixels. */
const GAP = 2;

let track = $state<HTMLElement>();
let ghost = $state<HTMLElement>();
let place = $state<{ left: number; width: number }>();

/** Measured, as the parts have a minimum width. */
const placeOf = (spot: ProgressSpot) => {
  if (isAside && ghost) {
    const start = ghost.offsetLeft;
    return spotExtent({ start, end: start + ghost.offsetWidth }, spot);
  }
  if (!track) return undefined;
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
  for (const element of [track, ...(track?.children ?? []), ghost])
    if (element) observer.observe(element);
  return () => observer.disconnect();
});
</script>

{#snippet drawn(part: ProgressPart, width: number)}
  <ProgressBarPart
    fill={part.fill}
    {...colorsOf(part)}
    {width}
    lit={part.lit}
    faded={main !== undefined && main !== part.key}
    onEnter={hoverable ? () => (active = part.key) : undefined}
    onLeave={hoverable ? () => (active = undefined) : undefined}
  />
{/snippet}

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
  {#if total > 0 || !aside}
    <span class="track" style:flex-grow={total || 1} bind:this={track}>
      {#each shown as part (part.key)}
        {@render drawn(part, percentOf(part.size, total))}
      {/each}
    </span>
  {/if}
  {#if aside && aside.size > 0}
    <span class="aside" style:flex-grow={aside.size} bind:this={ghost}>
      {@render drawn(aside, 100)}
    </span>
  {/if}
  {#if place}
    <ProgressBarSpot {...place} color={spotColor} />
  {/if}
</span>

<style lang="postcss">
  @reference "../theme.css";

  .bar {
    @apply relative flex gap-1;
  }
  /* In a layer: a class on it can then give it another width */
  @layer components {
    .bar {
      @apply w-full shrink-0;
    }
  }

  .track,
  .aside {
    /* As wide as what's in it, next to each other */
    @apply flex h-1.5 min-w-3 basis-0 transition-[flex-grow] duration-slow;
    .sm & {
      @apply h-1;
      --min-part: --spacing(1);
      --dot-radius: 1px;
    }
    .lg & {
      @apply h-4;
      --dot-radius: 1.5px;
      --dot-step: calc(--spacing(4) / 3);
    }
  }
  .track {
    @apply gap-0.5 overflow-hidden rounded-full bg-fill-strong;
  }
</style>
