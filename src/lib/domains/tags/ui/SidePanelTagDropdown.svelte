<script lang="ts">
import type { Snippet } from "svelte";
import IconPencilSquare from "#shared/ui/icons/IconPencilSquare.svelte";
import IconTrash from "#shared/ui/icons/IconTrash.svelte";
import DropdownDivider from "#shared/ui/molecules/DropdownDivider.svelte";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
import { createDeleteTagMutation } from "../api/mutations";
import type { Tag } from "../model/types";
import TagUpsertModal from "./TagUpsertModal.svelte";

type SidePanelTagDropdownProps = {
  /** Bindable value. */
  open?: boolean;
  tag: Tag;
  onRename: () => void;
  /** Called once `tag` is deleted. */
  onDeleted: () => void;
  /** The tag's row, with a `DropdownTrigger` opening the menu. */
  children: Snippet;
};
let {
  open = $bindable(false),
  tag,
  onRename,
  onDeleted,
  children,
}: SidePanelTagDropdownProps = $props();

const deleteTag = createDeleteTagMutation({ onSuccess: () => onDeleted() });
let confirmDeletion = $state(false);
$effect(() => {
  if (!open) confirmDeletion = false;
});

let showColorModal = $state(false);
</script>

<Dropdown bind:open>
  {@render children()}
  <DropdownMenu placement="bottom-start">
    <DropdownItem keepOpen={false} onclick={onRename}>
      {#snippet icon()}
        <IconPencilSquare />
      {/snippet}
      Rename
    </DropdownItem>
    <DropdownItem keepOpen={false} onclick={() => (showColorModal = true)}>
      {#snippet icon()}
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <circle cx="8" cy="8" r="5" fill={tag.color} />
        </svg>
      {/snippet}
      Change color
    </DropdownItem>
    <DropdownDivider />
    <DropdownItem
      onclick={() => {
        if (confirmDeletion) deleteTag.mutate(tag.id);
        else confirmDeletion = true;
      }}
    >
      {#snippet icon()}
        <IconTrash class="text-red-400" />
      {/snippet}
      <span class="text-red-400">
        {#if confirmDeletion}
          Confirm
        {:else}
          Delete
        {/if}
      </span>
    </DropdownItem>
  </DropdownMenu>
</Dropdown>
<TagUpsertModal bind:show={showColorModal} existingTag={tag} mode="color" />
