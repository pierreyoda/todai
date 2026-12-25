<script lang="ts">
import Chip from "#shared/ui/molecules/Chip.svelte";
import type { PeopleFilter } from "../state/peopleFilter.svelte";

/** Whose tickets are the only ones shown, in the header of a page: nothing if they're everyone's. */
type PressedPeopleChipProps = {
  filter: PeopleFilter;
};
const { filter }: PressedPeopleChipProps = $props();
</script>

{#if filter.isActive && filter.total.names}
  <Chip
    label={filter.total.names}
    tone="accent"
    onRemove={filter.clear}
    removeLabel="Show everyone's tickets"
    class="max-w-64"
  />
{/if}
