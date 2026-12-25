<script lang="ts">
import DropdownDivider from "#shared/ui/molecules/DropdownDivider.svelte";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import DropdownSelect from "#shared/ui/molecules/DropdownSelect.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
import { SORT_LABELS, TICKET_SORTS } from "../model/sorting";
import type { TicketSorting } from "../state/ticketSorting.svelte";
import TicketStatusesModal from "../sync/ui/TicketStatusesModal.svelte";

/** Chooses how the tickets of a chantier or of a sprint are sorted, and arranges their statuses: nothing for the other views. */
type TicketSortMenuProps = {
  sorting: TicketSorting;
};
const { sorting }: TicketSortMenuProps = $props();
</script>

{#if sorting.isAvailable}
  <Dropdown>
    <DropdownSelect title="Sort the tickets" class="min-w-36 shrink-0">
      {#snippet leading()}
        <span class="text-sm/6 text-slate-400">Sort:</span>
      {/snippet}
      {SORT_LABELS[sorting.current]}
    </DropdownSelect>
    <DropdownMenu keepOpenOnClick={false}>
      {#each TICKET_SORTS as sort (sort)}
        <DropdownItem
          selected={sorting.current === sort}
          onclick={() => sorting.pick(sort)}
        >
          {SORT_LABELS[sort]}
        </DropdownItem>
      {/each}
      {#if sorting.statuses.length > 0}
        <DropdownDivider />
        <DropdownItem onclick={() => (sorting.configuring = true)}>
          Configure statuses…
        </DropdownItem>
      {/if}
    </DropdownMenu>
  </Dropdown>
  {#if sorting.configuring}
    <TicketStatusesModal bind:show={sorting.configuring} />
  {/if}
{/if}
