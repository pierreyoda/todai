<script lang="ts">
import type { ClassValue } from "svelte/elements";
import Avatar from "#shared/ui/atoms/Avatar.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import { tooltip } from "#shared/ui/behaviors/tooltip.ts";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import DropdownSection from "#shared/ui/molecules/DropdownSection.svelte";
import DropdownSelect from "#shared/ui/molecules/DropdownSelect.svelte";
import { sidebarCollapsed } from "#shared/ui/molecules/sidebarContext.ts";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { PREVIOUS_VERSION } from "../model/previousVersion";
import type { Workspace } from "../model/types";

type WorkspacePickerProps = {
  workspaces: readonly Workspace[];
  selected: Workspace;
  onPicked: (workspace: Workspace) => void;
  /** Applied to the button opening it. */
  class?: ClassValue;
};
const {
  workspaces,
  selected,
  onPicked,
  class: extraClass,
}: WorkspacePickerProps = $props();

/** Its button then only shows the avatar of `selected`, with its name as a tooltip. */
const isInRail = sidebarCollapsed();
</script>

{#snippet status({ available, previousSchema, isActive }: Workspace)}
  {#if previousSchema}
    <Text
      as="span"
      size="small"
      weight="medium"
      tone="warning"
      title={PREVIOUS_VERSION.description}
    >
      {PREVIOUS_VERSION.label}
    </Text>
  {:else if !available}
    <Text as="span" size="small" weight="medium" tone="danger">Unavailable</Text>
  {:else if isActive}
    <Text as="span" size="small" weight="medium" level="muted">Active</Text>
  {/if}
{/snippet}

<Dropdown>
  <DropdownSelect
    class={extraClass}
    {@attach tooltip(isInRail() ? selected.name : null, {
      // Past the side panel's edge
      offset: 20,
    })}
  >
    {#snippet leading()}
      <Avatar name={selected.name} shape="square" size="xs" />
    {/snippet}
    <Inline as="span">
      <VisuallyHidden>Workspace:</VisuallyHidden>
      <Text
        as="span"
        size="control"
        level="strong"
        weight="semibold"
        truncate
        class="flex-1"
      >
        {selected.name}
      </Text>
      {@render status(selected)}
    </Inline>
  </DropdownSelect>
  <DropdownMenu keepOpenOnClick={false}>
    <DropdownSection label="Workspaces">
      {#each workspaces as workspace (workspace.id)}
        <DropdownItem onclick={() => onPicked(workspace)}>
          {#snippet leading()}
            <Avatar name={workspace.name} shape="square" size="xs" />
          {/snippet}
          <Inline as="span">
            <Text as="span" size="control" level="strong" truncate>
              {workspace.name}
            </Text>
            {@render status(workspace)}
          </Inline>
        </DropdownItem>
      {/each}
    </DropdownSection>
  </DropdownMenu>
</Dropdown>
