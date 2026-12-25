<script lang="ts">
import type { ClassValue } from "svelte/elements";
import { tooltip } from "#shared/ui/behaviors/tooltip.ts";
import IconChevronUpDown from "#shared/ui/icons/IconChevronUpDown.svelte";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import DropdownSection from "#shared/ui/molecules/DropdownSection.svelte";
import DropdownTrigger from "#shared/ui/molecules/DropdownTrigger.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
import { PREVIOUS_VERSION } from "../model/previousVersion";
import type { Workspace } from "../model/types";
import WorkspaceAvatar from "./WorkspaceAvatar.svelte";

type WorkspacePickerProps = {
  workspaces: readonly Workspace[];
  selected: Workspace;
  onPicked: (workspace: Workspace) => void;
  /**
   * Only the avatar of `selected` shown on its button, its name as a tooltip on the right: in the collapsed side
   * panel, whose labels the rest fades with (see `--side-panel-fade-in`).
   */
  compact?: boolean;
  /** Applied to the button opening it. */
  class?: ClassValue;
};
const {
  workspaces,
  selected,
  onPicked,
  compact = false,
  class: extraClass,
}: WorkspacePickerProps = $props();
</script>

{#snippet status({ available, previousSchema, isActive }: Workspace)}
  {#if previousSchema}
    <span class="status previous" title={PREVIOUS_VERSION.description}>
      {PREVIOUS_VERSION.label}
    </span>
  {:else if !available}
    <span class="status unavailable">Unavailable</span>
  {:else if isActive}
    <span class="status">Active</span>
  {/if}
{/snippet}

<Dropdown>
  <DropdownTrigger>
    {#snippet children(trigger)}
      <button
        {...trigger}
        class={["picker", compact && "compact", extraClass]}
        aria-label={`Workspace: ${selected.name}`}
        {@attach tooltip(compact ? selected.name : null, {
          // Past the side panel's edge
          offset: 20,
        })}
      >
        <WorkspaceAvatar name={selected.name} size="sm" />
        <span class="name">{selected.name}</span>
        {@render status(selected)}
        <IconChevronUpDown class="chevron text-slate-400" />
      </button>
    {/snippet}
  </DropdownTrigger>
  <DropdownMenu keepOpenOnClick={false}>
    <DropdownSection heading="Workspaces">
      {#each workspaces as workspace (workspace.id)}
        <DropdownItem onclick={() => onPicked(workspace)}>
          <span class="option">
            <WorkspaceAvatar name={workspace.name} size="sm" />
            <span class="name">{workspace.name}</span>
            {@render status(workspace)}
          </span>
        </DropdownItem>
      {/each}
    </DropdownSection>
  </DropdownMenu>
</Dropdown>

<style lang="postcss">
  @reference "tailwindcss";

  .picker {
    /* Layout: like an outline button, tighter on the avatar's side. Clips what a compact one hides. */
    @apply inline-flex min-w-0 items-center gap-2 overflow-hidden rounded-lg border border-white/15 py-[calc(--spacing(1.5)-1px)] pr-[calc(--spacing(2.5)-1px)] pl-[calc(--spacing(2)-1px)];
    /* Typography */
    @apply text-sm/6 font-semibold text-white;
    /* States */
    @apply cursor-pointer transition-colors hover:bg-white/5 aria-expanded:bg-white/5;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-500;
  }

  .option {
    @apply flex min-w-0 items-center gap-2;
  }

  .name {
    @apply min-w-0 truncate;
  }

  /* Takes the room of a widened button (see `class`), pushing its status and chevron to the end */
  .picker .name {
    @apply flex-1 text-left;
  }

  .status {
    @apply shrink-0 text-xs font-medium text-slate-400;
    &.unavailable {
      @apply text-red-400;
    }
    &.previous {
      @apply text-amber-300;
    }
  }

  /* Its avatar left, centered in a square: the rest fades out before being clipped, and back in once there's room */
  .picker {
    .name,
    .status,
    :global(.chevron) {
      transition: var(--side-panel-fade-in);
    }
    &.compact {
      .name,
      .status,
      :global(.chevron) {
        @apply opacity-0;
        transition: var(--side-panel-fade-out);
      }
      /* Not truncated while collapsing: it slides under the button's edge */
      .name {
        @apply shrink-0 basis-auto;
      }
    }
  }
</style>
