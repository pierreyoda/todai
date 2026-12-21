<script lang="ts">
import type { UUID } from "node:crypto";
import type { Day } from "#core/time";
import type { Tag } from "#domains/tags";
import FieldCheckbox from "#shared/ui/FieldCheckbox.svelte";
import { createSetTicketTagsMutation } from "../api/mutations";

type TicketLineItemTagToggleProps = {
  ticketId: UUID;
  ticketDay: Day;
  ticketTagsIds: readonly UUID[];
  tag: Tag;
};
const {
  ticketId,
  ticketDay,
  ticketTagsIds,
  tag,
}: TicketLineItemTagToggleProps = $props();

let assigned = $derived(!!ticketTagsIds.find((id) => id === tag.id));
const toggleTicketTag = createSetTicketTagsMutation();
</script>

<div class="container">
  <FieldCheckbox
    label="Assigned?"
    hideLabel
    bind:checked={assigned}
    onchange={(event) => {
      const toAssign = event.currentTarget.checked;
      const tagsIds = toAssign
        ? [...new Set([...ticketTagsIds, tag.id])]
        : ticketTagsIds.filter((id) => id !== tag.id);
      toggleTicketTag.mutate({ ticket: { id: ticketId, day: ticketDay }, tagIds: tagsIds });
    }}
  />
  <div class="flex items-center gap-2">
    <div class="rounded-xl w-4 h-4" style:background-color={tag.color}></div>
    <span class="text-white">{tag.name}</span>
  </div>
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .container {
    @apply flex items-center gap-4;
  }
</style>
