<script lang="ts">
import type { Tag } from "#domains/tags";
import Chip from "#shared/ui/molecules/Chip.svelte";

/** The tags that filter the tickets shown: each one can be removed. */
type TicketPanelFiltersProps = {
  selectedTags: readonly Tag[];
  onDismissedTag: (tagId: Tag["id"]) => void;
};
const { selectedTags, onDismissedTag }: TicketPanelFiltersProps = $props();
</script>

{#each selectedTags as { id, name, color } (id)}
  <Chip
    label={name}
    detail="(tag)"
    {color}
    size="md"
    onRemove={() => onDismissedTag(id)}
    removeLabel={`Stop filtering by ${name}`}
  />
{/each}
