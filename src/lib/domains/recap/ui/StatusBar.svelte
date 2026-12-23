<script lang="ts">
import type { StatusCounts } from "../model/types";

/** A bar of the tickets by status: done, in progress, then to do. Words next to it tell the same. */
type StatusBarProps = {
  counts: StatusCounts;
};
const { counts }: StatusBarProps = $props();

const STATUSES = ["done", "inProgress", "toDo"] as const;
</script>

<span class="bar" aria-hidden="true">
  {#each STATUSES as status (status)}
    {#if counts[status] > 0}
      <span class={["part", status]} style:flex-grow={counts[status]}></span>
    {/if}
  {/each}
</span>

<style lang="postcss">
  @reference "tailwindcss";

  .bar {
    @apply flex h-1 w-full gap-0.5 overflow-hidden rounded-full;
  }

  /* Even for one ticket among hundreds */
  .part {
    @apply min-w-1 basis-0 rounded-full bg-slate-600;
  }

  .done {
    @apply bg-emerald-400/80;
  }

  .inProgress {
    @apply bg-sky-400/90;
  }
</style>
