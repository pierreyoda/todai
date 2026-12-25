<script lang="ts">
import type { ClassValue, HTMLButtonAttributes } from "svelte/elements";
import { tooltip } from "../behaviors/tooltip";
import { colorOf, type Tone } from "../props";
import { extentOf, getTimeline } from "./timeline";

/** One task on a `Timeline`: Enter opens it. */
type TimelineBarProps = Omit<
  HTMLButtonAttributes,
  "class" | "style" | "children" | "color" | "type"
> & {
  /** In columns from the start of the timeline. */
  start: number;
  end: number;
  label: string;
  /** Its dates, for screen readers and in its tooltip. */
  detail?: string;
  tone?: Tone;
  /** Chosen by the user, e.g. a chantier's: in place of the tone. */
  color?: string | null;
  /** Its done part, from 0 to 1. */
  progress?: number;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  start,
  end,
  label,
  detail,
  tone = "info",
  color,
  progress = 0,
  class: extraClass,
  ...rest
}: TimelineBarProps = $props();

const timeline = getTimeline();
const extent = $derived(extentOf({ start, end }, timeline.count));
</script>

{#if extent}
  <button
    type="button"
    data-timeline-bar
    aria-label={[label, detail].filter(Boolean).join(", ")}
    {...rest}
    class={["bar", extraClass]}
    style:left={`${extent.left}%`}
    style:width={`${extent.width}%`}
    style:--bar-color={colorOf({ tone, color })}
    style:--progress={`${Math.min(1, Math.max(0, progress)) * 100}%`}
    {@attach tooltip(label, { hint: detail, side: "top" })}
  >
    <span class="label">{label}</span>
  </button>
{/if}

<style lang="postcss">
  @reference "../theme.css";

  .bar {
    @apply absolute flex h-6 min-w-6 cursor-pointer items-center overflow-hidden rounded-md border px-2 text-small text-content-strong focus-ring;
    @apply transition-colors duration-fast disabled:cursor-not-allowed disabled:opacity-50;
    border-color: color-mix(in oklab, var(--bar-color) 50%, transparent);
    /* Opaque: the lines of the columns are under it */
    background: linear-gradient(
        to right,
        color-mix(in oklab, var(--bar-color) 30%, transparent) var(--progress),
        transparent var(--progress)
      )
      color-mix(in oklab, var(--bar-color) 10%, var(--color-surface-page));
    &:enabled:hover {
      border-color: var(--bar-color);
    }
  }

  .label {
    @apply min-w-0 truncate;
  }
</style>
