<script lang="ts">
import { type Progress, progressParts } from "#domains/planning";

/** A bar of the tickets by status, by weight: done, in progress, then to do. Words next to it tell the same. */
type StatusBarProps = {
  progress: Progress;
};
const { progress }: StatusBarProps = $props();

const STATUS_OF = {
  completed: "done",
  almostDone: "inProgress",
  started: "inProgress",
  left: "toDo",
} as const;
const shares = $derived.by(() => {
  const shares = { done: 0, inProgress: 0, toDo: 0 };
  for (const { state, share } of progressParts(progress))
    shares[STATUS_OF[state]] += share;
  return shares;
});
const STATUSES = ["done", "inProgress", "toDo"] as const;
</script>

<span class="bar" aria-hidden="true">
  {#each STATUSES as status (status)}
    {#if shares[status] > 0}
      <span class={["part", status]} style:flex-grow={shares[status]}></span>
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
