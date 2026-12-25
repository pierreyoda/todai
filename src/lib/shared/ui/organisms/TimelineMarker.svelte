<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { colorOf, type Tone } from "../props";
import { getTimeline } from "./timeline";

/** A moment on a `Timeline`: a milestone, or the current day. */
type TimelineMarkerProps = Omit<
  HTMLAttributes<HTMLSpanElement>,
  "class" | "style" | "children"
> & {
  /** In columns from the start of the timeline. */
  at: number;
  label: string;
  tone?: Tone;
  /** A line as tall as what it's on, rather than a mark. */
  line?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  at,
  label,
  tone = "accent",
  line = false,
  class: extraClass,
  ...rest
}: TimelineMarkerProps = $props();

const timeline = getTimeline();
const isShown = $derived(at >= 0 && at <= timeline.count);
</script>

{#if isShown}
  <span
    role="img"
    aria-label={label}
    title={label}
    {...rest}
    class={["marker", line ? "line" : "mark", extraClass]}
    style:left={`${(at / timeline.count) * 100}%`}
    style:background-color={colorOf({ tone })}
  ></span>
{/if}

<style lang="postcss">
  @reference "../theme.css";

  .marker {
    @apply absolute -translate-x-1/2;
  }
  .mark {
    @apply size-3 rotate-45 rounded-sm;
  }
  .line {
    @apply inset-y-0 w-0.5 rounded-full;
  }
</style>
