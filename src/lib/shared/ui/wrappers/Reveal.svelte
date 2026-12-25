<script lang="ts">
import type { Snippet } from "svelte";
import { cubicOut } from "svelte/easing";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { prefersReducedMotion } from "svelte/motion";
import {
  fade,
  type ScaleParams,
  type SlideParams,
  scale,
  slide,
  type TransitionConfig,
} from "svelte/transition";

/** An element that comes and goes: only created while it's shown. No motion if it's there from the start. */
type RevealProps = Omit<HTMLAttributes<HTMLDivElement>, "class" | "style"> & {
  children?: Snippet;
  show: boolean;
  /** `slide` also makes the room for it, for what's in the flow of a page. */
  effect?: "fade" | "slide" | "scale";
  /** For its placement only. */
  class?: ClassValue;
};
const {
  children,
  show,
  effect = "fade",
  class: extraClass,
  ...rest
}: RevealProps = $props();

/** Those of the tokens `duration-fast` and `duration-normal`. */
const DURATIONS = { fade: 150, slide: 200, scale: 200 };

const reveal = (element: HTMLElement): TransitionConfig => {
  const options: SlideParams & ScaleParams = {
    duration: prefersReducedMotion.current ? 0 : DURATIONS[effect],
    easing: cubicOut,
  };
  if (effect === "slide") return slide(element, options);
  if (effect === "scale") return scale(element, { ...options, start: 0.95 });
  return fade(element, options);
};
</script>

{#if show}
  <div {...rest} class={["min-w-0", extraClass]} transition:reveal>
    {@render children?.()}
  </div>
{/if}
