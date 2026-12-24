<script lang="ts">
import { backOut } from "svelte/easing";
import { prefersReducedMotion } from "svelte/motion";

/** The light on a ticket in the bar around it, in `--bar-color`: it slides when it moves. */
type PlanningBarSpotProps = {
  /** In pixels, as is `width`. */
  left: number;
  width: number;
};
const { left, width }: PlanningBarSpotProps = $props();

/** Comes out of the bar, then back into it. */
const pop = (_: Element) => ({
  duration: prefersReducedMotion.current ? 0 : 260,
  easing: backOut,
  css: (t: number) =>
    `opacity: ${Math.min(1, t)}; transform: scaleY(${0.4 + 0.6 * t})`,
});
</script>

<span
  class="spot"
  style:left={`${left}px`}
  style:width={`${width}px`}
  transition:pop
></span>

<style lang="postcss">
  @reference "tailwindcss";

  .spot {
    @apply pointer-events-none absolute -inset-y-0.5 rounded-full;
    @apply transition-[left,width] duration-300 motion-reduce:transition-none;
    /* Goes a little too far, then settles */
    transition-timing-function: cubic-bezier(0.3, 1.35, 0.5, 1);
    background: color-mix(in oklab, var(--bar-color), white 35%);

    &::after {
      @apply absolute inset-0 rounded-full motion-safe:animate-[breathe_1.8s_ease-in-out_infinite];
      content: "";
      box-shadow: 0 0 10px 1px --alpha(var(--bar-color) / 80%);
    }
  }

  @keyframes breathe {
    50% {
      opacity: 0.45;
    }
  }
</style>
