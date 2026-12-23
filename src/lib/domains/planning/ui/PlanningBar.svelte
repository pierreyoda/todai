<script lang="ts">
import type { Progress } from "../model/types";

/**
 * A bar of the completed tickets, then of those in progress if they're to be told, striped: words next to it are to
 * tell the same. As wide as `--progress-width`.
 */
type PlanningBarProps = {
  progress: Progress & { startedCount?: number };
  /** Pink by default. */
  color?: string;
};
const { progress, color }: PlanningBarProps = $props();

const { count, completedCount, startedCount = 0 } = $derived(progress);
const percentOf = (part: number) => (count > 0 ? (part / count) * 100 : 0);
</script>

<span class="track" style:--progress-color={color} aria-hidden="true">
  <span class="bar" style:width="{percentOf(completedCount)}%"></span>
  {#if startedCount > 0}
    <span
      class={["bar started", completedCount > 0 && "after"]}
      style:width="{percentOf(startedCount)}%"
    ></span>
  {/if}
</span>

<style lang="postcss">
  @reference "tailwindcss";

  .track {
    @apply flex h-1.5 w-(--progress-width,--spacing(32)) shrink-0 overflow-hidden rounded-full bg-white/10;
    --bar-color: var(--progress-color, var(--color-pink-400));
  }

  .bar {
    @apply block h-full rounded-full bg-(--bar-color);
    @apply transition-[width] duration-300 motion-reduce:transition-none;
  }

  /* The same color toned down, told apart from the completed ones by its stripes too: whatever the color, e.g. a gray */
  .started {
    background: repeating-linear-gradient(
      -45deg,
      --alpha(var(--bar-color) / 70%) 0 3px,
      --alpha(var(--bar-color) / 30%) 3px 6px
    );
    /* Even for one ticket among hundreds */
    @apply min-w-2.5 shrink-0;

    &.after {
      @apply ml-0.5;
    }
  }
</style>
