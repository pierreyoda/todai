<script lang="ts">
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import DropdownSelect from "#shared/ui/molecules/DropdownSelect.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
import type { AddedLead } from "../state/addedLead.svelte";

/** Chooses whose chantiers are shown among the ones that the synced sprints added. */
type AddedLeadSelectProps = {
  lead: AddedLead;
  /** The name of the column in Notion. */
  label: string;
};
const { lead, label }: AddedLeadSelectProps = $props();
</script>

<Dropdown>
  <DropdownSelect title="Filter by {label}" class="max-w-full min-w-56">
    {#snippet leading()}
      <span class="shrink-0 text-sm/6 text-slate-400">{label}:</span>
    {/snippet}
    {lead.current?.label}
  </DropdownSelect>
  <!-- Many people can lead some: below the select rather than over it -->
  <DropdownMenu keepOpenOnClick={false} class="max-h-80!">
    {#each lead.options as { leadId, label: name } (leadId)}
      <DropdownItem
        selected={lead.current?.leadId === leadId}
        onclick={() => lead.pick(leadId)}
      >
        {name}
      </DropdownItem>
    {/each}
  </DropdownMenu>
</Dropdown>
