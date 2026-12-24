<script lang="ts">
/**
 * A part of the bar of some tickets, or its key next to the words that tell the same: in `--bar-color`, the less so the
 * further they are from being completed.
 */
type PlanningBarPartProps = {
  state: "completed" | "almostDone" | "started";
  /** In percents of the bar: as a key if not set. */
  width?: number;
  /** Whether it gives way to another part. */
  isFaded?: boolean;
};
const { state, width, isFaded = false }: PlanningBarPartProps = $props();
</script>

<span
  class={["part", state, width === undefined && "key", isFaded && "faded"]}
  style:width={width === undefined ? undefined : `${width}%`}
  aria-hidden="true"
></span>

<style lang="postcss">
  @reference "tailwindcss";

  /* Wide enough to be seen, even for one ticket among hundreds */
  .part {
    @apply block h-full min-w-2.5 rounded-full;
    @apply transition-[width,opacity] duration-300 motion-reduce:transition-none;
  }

  .key {
    @apply h-1.5 w-2.5;
  }

  .faded {
    @apply opacity-35;
  }

  .completed {
    @apply bg-(--bar-color);
  }

  .almostDone {
    background: --alpha(var(--bar-color) / 55%);
  }

  /* Told apart by its stripes too: whatever the color, e.g. a gray */
  .started {
    background: repeating-linear-gradient(
      -45deg,
      --alpha(var(--bar-color) / 60%) 0 2px,
      --alpha(var(--bar-color) / 18%) 2px 5px
    );
  }
</style>
