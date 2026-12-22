<script lang="ts">
import type { SprintState } from "../model/sprints";

type SprintBadgeProps = { state: SprintState };
const { state }: SprintBadgeProps = $props();

const LABELS = {
  current: "Current",
  upcoming: "Upcoming",
  ended: "Ended",
} as const;
</script>

<span class={["badge", state]}>{LABELS[state]}</span>

<style lang="postcss">
  @reference "tailwindcss";

  .badge {
    @apply inline-flex h-5.5 shrink-0 items-center rounded-md px-2 ring-1 ring-inset;
    @apply bg-white/5 text-xs/4 font-semibold whitespace-nowrap text-slate-300 ring-white/10;

    &.current {
      @apply bg-pink-400/14 text-pink-300 ring-pink-400/35;
    }
  }
</style>
