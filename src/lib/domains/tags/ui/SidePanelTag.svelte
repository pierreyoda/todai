<script lang="ts">
import { tick } from "svelte";
import { contextMenu } from "#shared/ui/behaviors/contextMenu.ts";
import { tooltip } from "#shared/ui/behaviors/tooltip.ts";
import IconEllipsisVertical from "#shared/ui/icons/IconEllipsisVertical.svelte";
import DropdownTrigger from "#shared/ui/molecules/DropdownTrigger.svelte";
import EditableText from "#shared/ui/molecules/EditableText.svelte";
import { createUpdateTagMutation } from "../api/mutations";
import type { Tag } from "../model/types";
import SidePanelTagDropdown from "./SidePanelTagDropdown.svelte";

type SidePanelTagProps = {
  tag: Tag;
  selected: boolean;
  onSelectedChanged: (selected: boolean) => void;
  /**
   * In the collapsed side panel: only its dot then, its name and count as a tooltip, and without its menu (renaming
   * it wouldn't fit).
   */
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
let selectButton = $state<HTMLButtonElement>();
const startRenaming = () => (renaming = true);
const stopRenaming = async () => {
  renaming = false;
  await tick();
  // Its field replaced the tag's button: back on it, unless the focus moved elsewhere (e.g. clicking away)
  if (document.activeElement === document.body) selectButton?.focus();
};

let menuOpen = $state(false);
</script>

<li
  class={[
    "tag",
    selected && "selected",
    renaming && "renaming",
    collapsed && "collapsed",
  ]}
  style:--tag-color={tag.color}
>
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
      class="row"
      {@attach !renaming &&
        !collapsed &&
        contextMenu(() => (menuOpen = true))}
    >
      {#if renaming}
        <div class="item">
          <span class="dot" aria-hidden="true"></span>
          <EditableText
            as="span"
            bind:value={() => tag.name, saveName}
            bind:editing={
              () => renaming, (editing) => !editing && stopRenaming()
            }
            label={`Name of tag "${tag.name}"`}
            class="min-w-0 flex-1 text-sm/6 font-medium text-white"
          />
        </div>
      {:else}
        <button
          type="button"
          bind:this={selectButton}
          class="item select"
          aria-pressed={selected}
          onclick={() => onSelectedChanged(!selected)}
          {@attach tooltip(collapsed ? tag.name : null, {
            hint: tag.linkedTicketsCount?.toString(),
            // Past the side panel's edge
            offset: 20,
          })}
        >
          <span class="dot" aria-hidden="true"></span>
          <span class="name" title={tag.name}>{tag.name}</span>
          {#if tag.linkedTicketsCount !== undefined}
            <span
              class={["count", tag.linkedTicketsCount === 0 && "empty"]}
              title={`${tag.linkedTicketsCount} tickets`}
            >
              {tag.linkedTicketsCount}<span class="sr-only"> tickets</span>
            </span>
          {/if}
        </button>
        <DropdownTrigger>
          {#snippet children(trigger)}
            <button
              {...trigger}
              class="menu-button"
              title="Options"
              aria-label={`Options for tag "${tag.name}"`}
            >
              <IconEllipsisVertical />
            </button>
          {/snippet}
        </DropdownTrigger>
      {/if}
    </div>
  </SidePanelTagDropdown>
</li>

<style lang="postcss">
  @reference "tailwindcss";

  .row {
    @apply relative;
  }

  /* The tag's button, or its name's field while renaming it */
  .item {
    /* Layout: dots and names line up with the links' icons and labels */
    @apply flex w-full items-center gap-3 rounded-md px-2.5 py-1.5 text-left;
  }

  .select {
    @apply cursor-pointer transition-colors hover:bg-white/5;
    /* Inset: the section clips what overflows it */
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-500;
  }

  .dot {
    /* Centered in the same width as the links' icons */
    @apply mx-0.75 size-2.5 shrink-0 rounded-full bg-(--tag-color) transition-shadow;
    /* Light inner edge, so that the darkest colors stand out from the panel */
    @apply shadow-[inset_0_0_0_1px_--theme(--color-white/15%)];
  }

  .name {
    @apply min-w-0 flex-1 truncate text-sm/6 text-slate-300;
    transition:
      color 150ms,
      var(--side-panel-fade-in);
    .select:hover & {
      @apply text-white;
    }
  }

  .count {
    /* Layout: fixed minimum width so single and double digits line up */
    @apply min-w-5 shrink-0 text-right transition-opacity;
    /* Typography */
    @apply text-xs font-medium text-slate-400 tabular-nums;
    &.empty {
      @apply text-slate-600;
    }
  }

  /* Fading with the side panel's labels (see `--side-panel-fade-in`) */
  .collapsed {
    .name {
      /* Not truncated while collapsing: it slides under the panel's edge */
      @apply shrink-0 basis-auto opacity-0;
      transition:
        color 150ms,
        var(--side-panel-fade-out);
    }
    .count {
      @apply opacity-0;
      transition: var(--side-panel-fade-out);
    }
    .menu-button {
      @apply invisible;
    }
  }

  .menu-button {
    /* Layout: over the count, which gives way to it */
    @apply absolute top-1/2 right-1.5 grid size-6 -translate-y-1/2 cursor-pointer place-items-center rounded-md;
    /* States: only revealed with the tag hovered or focused, or its menu open */
    @apply text-slate-400 opacity-0 transition hover:bg-white/10 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-500;
    @apply aria-expanded:bg-white/10 aria-expanded:text-white;
  }

  .row:hover,
  .row:has(:focus-visible),
  .row:has(.menu-button[aria-expanded="true"]) {
    .menu-button {
      @apply opacity-100;
    }
    .count {
      @apply opacity-0;
    }
  }

  /* Tinted with the tag's color, with a thin accent on the leading edge, like the tickets it highlights */
  .selected {
    .select {
      @apply bg-[color-mix(in_oklab,var(--tag-color)_15%,transparent)] shadow-[inset_2px_0_0_var(--tag-color)];
      @apply hover:bg-[color-mix(in_oklab,var(--tag-color)_22%,transparent)];
    }
    .dot {
      @apply ring-3 ring-(--tag-color)/25;
    }
    .name {
      @apply font-medium text-white;
    }
    .count {
      @apply text-white;
    }
  }

  /* Its name being edited, in place */
  .renaming .item {
    @apply bg-white/5 ring-1 ring-blue-500/60 ring-inset;
  }
</style>
