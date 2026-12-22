<script lang="ts">
import type { ClassValue } from "svelte/elements";

import type { Tag } from "#domains/tags";
import TicketPanelAppliedFilter from "./TicketPanelAppliedFilter.svelte";

type TicketPanelFiltersProps = {
  selectedTags: readonly Tag[];
  onDismissedTag: (tagId: Tag["id"]) => void;
  class?: ClassValue;
};
const {
  selectedTags,
  onDismissedTag,
  class: extraClass,
}: TicketPanelFiltersProps = $props();
</script>

<div class={["container", extraClass]}>
  {#each selectedTags as tag (tag.id)}
    <TicketPanelAppliedFilter
      onDismiss={() => onDismissedTag(tag.id)}
      class="text-sm"
    >
      <span style:color={tag.color}>{tag.name}</span>
      <span class="text-white">(tag)</span>
    </TicketPanelAppliedFilter>
  {/each}
</div>
