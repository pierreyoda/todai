<script lang="ts">
import type { UUID } from "node:crypto";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import type { Selection } from "#shared/utils/selection.svelte.ts";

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

<!-- Its checkbox above those of the tickets: past the padding of the list, then of a line, and their border -->
<FieldCheckbox
  bind:ref
  checked={selection.isAll}
  indeterminate={selected > 0 && !selection.isAll}
  onchange={() => selection.toggleAll()}
  class="my-1 ml-[calc(--spacing(9.5)+5px)] w-max shrink-0"
>
  {#snippet label()}
    {#if selected > 0}
      <Text as="span" size="control" level="strong" weight="medium" tabular>
        {selected} of {count} selected
      </Text>
    {:else}
      <Text as="span" size="control" level="muted">Select all</Text>
    {/if}
  {/snippet}
</FieldCheckbox>
