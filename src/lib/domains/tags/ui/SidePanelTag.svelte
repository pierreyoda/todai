<script lang="ts">
import { tick } from "svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import { contextMenu } from "#shared/ui/behaviors/contextMenu.ts";
import IconEllipsisVertical from "#shared/ui/icons/IconEllipsisVertical.svelte";
import DropdownTrigger from "#shared/ui/molecules/DropdownTrigger.svelte";
import EditableText from "#shared/ui/molecules/EditableText.svelte";
import NavItem from "#shared/ui/molecules/NavItem.svelte";
import { createUpdateTagMutation } from "../api/mutations";
import type { Tag } from "../model/types";
import SidePanelTagDropdown from "./SidePanelTagDropdown.svelte";

type SidePanelTagProps = {
  tag: Tag;
  selected: boolean;
  onSelectedChanged: (selected: boolean) => void;
  /** In the collapsed side panel: without its menu then (renaming it wouldn't fit). */
  collapsed?: boolean;
};
const {
  tag,
  selected,
  onSelectedChanged,
  collapsed = false,
}: SidePanelTagProps = $props();

const updateTagName = createUpdateTagMutation();
const saveName = (name: string) => {
  // Also called when confirming the unchanged name
  if (name !== tag.name) updateTagName.mutate({ id: tag.id, name });
};

let renaming = $state(false);
let item = $state<HTMLElement>();
const startRenaming = () => (renaming = true);
const stopRenaming = async () => {
  renaming = false;
  await tick();
  // Its field replaced the tag's button: back on it, unless the focus moved elsewhere (e.g. clicking away)
  if (document.activeElement === document.body) item?.focus();
};

let menuOpen = $state(false);
</script>

{#snippet nameField()}
  <EditableText
    bind:value={() => tag.name, saveName}
    bind:editing={
      () => renaming, (editing) => !editing && stopRenaming()
    }
    label={`Name of tag "${tag.name}"`}
  />
{/snippet}

<li>
  <SidePanelTagDropdown
    bind:open={menuOpen}
    {tag}
    onRename={startRenaming}
    onDeleted={() => {
      // Its tickets would otherwise stay filtered by a tag that no longer exists
      if (selected) onSelectedChanged(false);
    }}
  >
    <!-- Not while renaming: right-clicking its field shows the field's own menu (cut, copy, paste...) -->
    <div
      {@attach !renaming &&
        !collapsed &&
        contextMenu(() => (menuOpen = true))}
    >
      <NavItem
        bind:ref={item}
        as="div"
        label={tag.name}
        color={tag.color}
        count={tag.linkedTicketsCount}
        countLabel={`${tag.linkedTicketsCount} tickets`}
        {selected}
        onclick={() => onSelectedChanged(!selected)}
        field={renaming ? nameField : undefined}
      >
        {#snippet action()}
          <DropdownTrigger>
            {#snippet children(trigger)}
              <IconButton
                {...trigger}
                icon={IconEllipsisVertical}
                label={`Options for tag "${tag.name}"`}
                size="xs"
              />
            {/snippet}
          </DropdownTrigger>
        {/snippet}
      </NavItem>
    </div>
  </SidePanelTagDropdown>
</li>
