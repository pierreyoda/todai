<script lang="ts">
import type { UUID } from "node:crypto";
import type { Selection } from "#shared/utils/selection.svelte.ts";
import SelectionBox from "./SelectionBox.svelte";

/** Above a list, selects all the synced tickets that it shows. */
type SelectAllTicketsProps = {
  selection: Selection<UUID>;
  /** How many can be selected. */
  count: number;
  /** Bindable: its checkbox. */
  ref?: HTMLInputElement;
};
let { selection, count, ref = $bindable() }: SelectAllTicketsProps = $props();

const selected = $derived(selection.ids.length);
</script>

<label class="all">
  <SelectionBox
    bind:ref
    checked={selection.isAll}
    indeterminate={selected > 0 && !selection.isAll}
    onchange={() => selection.toggleAll()}
  />
  {#if selected > 0}
    <span class="count">{selected} of {count} selected</span>
  {:else}
    Select all
  {/if}
</label>

<style lang="postcss">
  @reference "tailwindcss";

  /* Its checkbox above those of the tickets: past the padding of the list, then of a line, and their border */
  .all {
    @apply flex w-max shrink-0 cursor-pointer items-center gap-3.5 py-1 pr-2 pl-[calc(--spacing(9.5)+5px)];
    @apply text-sm/6 text-slate-400 select-none hover:text-slate-200;
  }

  .count {
    @apply font-medium text-white tabular-nums;
  }
</style>
