<script lang="ts">
import type { UUID } from "node:crypto";
import { createQuery } from "@tanstack/svelte-query";
import { tagsQueryOptions } from "#domains/tags";
import Dot from "#shared/ui/atoms/Dot.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import Chip from "#shared/ui/molecules/Chip.svelte";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import DropdownTrigger from "#shared/ui/molecules/DropdownTrigger.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";

/**
 * The tags of a ticket, as a field of its form: added and removed here, then saved with the rest once it's submitted.
 * The same for a ticket to create, which has none to save them to yet.
 */
type TicketTagsEditorProps = {
  /** Bindable. */
  tagIds: readonly UUID[];
};
let { tagIds = $bindable() }: TicketTagsEditorProps = $props();

const tags = createQuery(() => tagsQueryOptions);
/** In the order of the tags, as in the lists. */
const assignedTags = $derived(
  tags.data?.filter(({ id }) => tagIds.includes(id)) ?? [],
);

const assign = (id: UUID, assigned: boolean) => {
  tagIds = assigned ? [...tagIds, id] : tagIds.filter((tagId) => tagId !== id);
};
</script>

<Section title="Tags" level={3} size="control" gap="xs">
  {#snippet actions()}
    <Dropdown>
      <DropdownTrigger>
        {#snippet children(trigger)}
          <IconButton icon={IconPlus} label="Choose its tags" size="sm" {...trigger} />
        {/snippet}
      </DropdownTrigger>
      <!-- Left open, to choose several -->
      <DropdownMenu placement="bottom-end">
        {#each tags.data ?? [] as tag (tag.id)}
          {@const assigned = tagIds.includes(tag.id)}
          <DropdownItem checked={assigned} onclick={() => assign(tag.id, !assigned)}>
            {#snippet leading()}<Dot color={tag.color} />{/snippet}
            {tag.name}
          </DropdownItem>
        {:else}
          <DropdownItem disabled>No tags yet</DropdownItem>
        {/each}
      </DropdownMenu>
    </Dropdown>
  {/snippet}
  {#if assignedTags.length > 0}
    <Inline as="ul" role="list" wrap>
      {#each assignedTags as { id, name, color } (id)}
        <li class="flex min-w-0">
          <Chip
            label={name}
            {color}
            onRemove={() => assign(id, false)}
            removeLabel={`Remove the tag ${name}`}
          />
        </li>
      {/each}
    </Inline>
  {:else}
    <Text level="muted">No tags</Text>
  {/if}
</Section>
