<script lang="ts">
import { backOut } from "svelte/easing";
import { prefersReducedMotion } from "svelte/motion";

/** The light on a part of the `ProgressBar` around it: it slides when it moves. */
type ProgressBarSpotProps = {
  /** In pixels, as is `width`. */
  left: number;
  width: number;
  /** Any CSS color, that it's a lighter version of. */
  color: string;
};
const { left, width, color }: ProgressBarSpotProps = $props();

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
  style:--spot-color={color}
  style:left={`${left}px`}
  style:width={`${width}px`}
  transition:pop
></span>

<style lang="postcss">
  @reference "../theme.css";

  .spot {
    @apply pointer-events-none absolute -inset-y-0.5 rounded-full;
    @apply transition-[left,width] duration-slow;
    /* Goes a little too far, then settles: less than `ease-spring`, for such a small thing */
    transition-timing-function: cubic-bezier(0.3, 1.35, 0.5, 1);
    background: color-mix(
      in oklab,
      var(--spot-color),
      var(--color-content-on-solid) 35%
    );

    &::after {
      @apply absolute inset-0 rounded-full;
      content: "";
      box-shadow: 0 0 10px 1px
        color-mix(in oklab, var(--spot-color) 80%, transparent);
      animation: breathe 1.8s ease-in-out infinite;
    }
  }

  @keyframes breathe {
    50% {
      opacity: 0.45;
    }
  }
</style>
