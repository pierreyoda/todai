<script lang="ts">
import type { Recap } from "../model/types";
import StatusBar from "./StatusBar.svelte";

/** How far all the tickets of the columns are. */
type RecapTotalProps = {
  total: Recap["total"];
  /** Where the sprint is, e.g. "12 days left". */
  days: string;
};
const { total, days }: RecapTotalProps = $props();
</script>

<div class="total">
  <span class="bar"><StatusBar progress={total.progress} /></span>
  <span class="part done">{total.counts.done} done</span>
  <span class="part inProgress">{total.counts.inProgress} in progress</span>
  <span class="part">{total.counts.toDo} to do</span>
  <span class="text-slate-400">{days}</span>
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .total {
    @apply flex flex-wrap items-center gap-x-4 gap-y-1 text-[13px]/5 text-slate-300 tabular-nums;
  }

  .bar {
    @apply w-56;
  }

  .part {
    @apply flex items-center gap-2;
    @apply before:size-2 before:rounded-full before:bg-slate-600;

    &.done {
      @apply before:bg-emerald-400/80;
    }

    &.inProgress {
      @apply before:bg-sky-400/90;
    }
  }
</style>
