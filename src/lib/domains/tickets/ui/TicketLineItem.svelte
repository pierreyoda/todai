<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { attachDraggable, attachDroppable } from "@thisux/sveltednd";
import { taskProgress } from "#core/markdown";
import type { Tag } from "#domains/tags";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import IconCheckCircle from "#shared/ui/icons/IconCheckCircle.svelte";
import IconClock from "#shared/ui/icons/IconClock.svelte";
import IconEllipsisVertical from "#shared/ui/icons/IconEllipsisVertical.svelte";
import IconGripVertical from "#shared/ui/icons/IconGripVertical.svelte";
import EditableText from "#shared/ui/molecules/EditableText.svelte";
import { formatDateTime } from "#shared/utils/timestamps.ts";
import {
  createToggleTicketMutation,
  createUpdateTicketMutation,
} from "../api/mutations";
import TicketPick from "../bulkEdit/ui/TicketPick.svelte";
import { linkProvider } from "../links/model/links";
import { doneSuggestion } from "../links/model/statuses";
import type { TicketLink } from "../links/model/types";
import TicketLinkChip from "../links/ui/TicketLinkChip.svelte";
import { formatEstimates } from "../model/estimates";
import type { Placement, Ticket, TicketScope } from "../model/types";
import { createTicketPlanning } from "../state/planningGroups.svelte";
import NotionPeople from "../sync/ui/NotionPeople.svelte";
import OpenInNotionButton from "../sync/ui/OpenInNotionButton.svelte";
import TicketAssignee from "./TicketAssignee.svelte";
import TicketBadge from "./TicketBadge.svelte";
import TicketCheckbox from "./TicketCheckbox.svelte";
import TicketDescriptionMarker from "./TicketDescriptionMarker.svelte";
import TicketDropdownMenu from "./TicketDropdownMenu.svelte";
import TicketPlanningMarks from "./TicketPlanningMarks.svelte";
import TicketUpsertModal from "./TicketUpsertModal.svelte";

type TicketLineItemProps = {
  item: Ticket;
  /** The view its list is of. */
  scope: TicketScope;
  tags: readonly Tag[];
  /**
   * Set to let it be reordered among the tickets as completed as it, by dragging its handle (or from the keyboard, with
   * the handle focused): called with each one dropped on it.
   */
  onReorder?: (droppedId: Ticket["id"], placement: Placement) => void;
  /** Set if the tickets of its list can be selected, to act on several at once. */
  picking?: {
    /** Not if it isn't synced. */
    canPick: boolean;
    picked: boolean;
    /** Whether some are selected. */
    isSelecting: boolean;
    onToggle: (options: { range: boolean }) => void;
  };
};
const { item, scope, tags, onReorder, picking }: TicketLineItemProps = $props();

/** What's dragged: as plain data, as it's serialized during a drag. Its title is announced from the keyboard. */
type DraggedTicket = Pick<Ticket, "id" | "title">;
/** Completed tickets and the others are reordered separately, as they're listed. */
const dropGroup = $derived(item.completed ? "completed-tickets" : "tickets");

let row = $state<HTMLLIElement>();
/** While dragged or moved from the keyboard: not on a mere click of the handle, which also starts a drag. */
let dragged = $state(false);
/**
 * Whether the pointer is over it: tracked rather than read from `:hover`, which WebKit leaves on the row a drag started
 * from until the next click, as it never gets the mouse's release during a drag.
 */
let hovered = $state(false);
/** The row follows the pointer while its handle is dragged, rather than the handle alone. */
const setRowDragImage = (event: DragEvent) => {
  if (!row || !event.dataTransfer) return;
  const { left, top } = row.getBoundingClientRect();
  event.dataTransfer.setDragImage(
    row,
    event.clientX - left,
    event.clientY - top,
  );
};

// Its links show their status through the workspace's connection to their provider, if any
const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const connected = (link: TicketLink) => {
  const provider = linkProvider(link);
  return !!provider && isConnected(activeWorkspace.data, provider);
};

// Resolved from the tags list, so they follow tag renames without refetching tickets
const itemTags = $derived(tags.filter((tag) => item.tagIds.includes(tag.id)));

const planning = createTicketPlanning(
  () => item,
  () => scope,
);

// Follows the server state, but is checked/unchecked right away on click.
let completed = $derived(item.completed);
const toggleCompleted = createToggleTicketMutation(() => item, {
  onError: () => (completed = item.completed),
});
/** Its link whose item is done with (e.g. a merged pull request), if any, which suggests marking it as done. */
const doneBecause = $derived(
  activeWorkspace.data?.linksSuggestDone
    ? doneSuggestion({
        completed,
        links: item.links.filter(connected),
        notion: item.notion,
      })
    : undefined,
);

// svelte-ignore state_referenced_locally: edited locally, then saved
let editedTitle = $state(item.title);
const updateTitle = createUpdateTicketMutation({
  onError: () => (editedTitle = item.title),
});
const saveTitle = (title: string) => {
  editedTitle = title;
  // Also called when confirming the unchanged title
  if (title !== item.title)
    updateTitle.mutate({ ticket: item, changes: { title } });
};

let openedDropdownMenu = $state(false);
let menuButton = $state<HTMLButtonElement>();

let showEditModal = $state(false);
/** Whether the edit modal was opened to edit the description: its editor is then focused. */
let editingDescription = $state(false);
const openEditModal = (description: boolean) => {
  editingDescription = description;
  showEditModal = true;
};

/** Its description's tasks, counted next to its tags. */
const tasks = $derived(taskProgress(item.description ?? ""));
</script>

<li
  bind:this={row}
  class={[
    "ticket-item",
    item.completed && "completed",
    dragged && "dragged",
    hovered && "hovered",
    picking?.picked && "picked",
  ]}
  data-ticket-id={item.id}
  onpointerenter={() => (hovered = true)}
  onpointerleave={() => (hovered = false)}
  {@attach attachDroppable<DraggedTicket>(() => ({
    container: item.id,
    containerGroup: dropGroup,
    disabled: !onReorder,
    attributes: { dragOverClass: "drop-target" },
    callbacks: {
      onDrop: ({ draggedItem, dropPosition }) => {
        if (dropPosition) onReorder?.(draggedItem.id, dropPosition);
      },
    },
  }))}
>
  {#if onReorder}
    <!-- The only part to drag the ticket by: dragging the whole row would get in the way of selecting text in its
         title's field. Focusable, to move it with the keyboard (Space, arrows, Space). -->
    <span
      class="drag-handle"
      role="button"
      tabindex="0"
      aria-label={`Reorder “${item.title}”`}
      title="Drag to reorder"
      ondragstart={setRowDragImage}
      {@attach attachDraggable<DraggedTicket>(() => ({
        container: item.id,
        containerGroup: dropGroup,
        dragData: { id: item.id, title: item.title },
        keyboard: true,
        attributes: { draggingClass: "grabbed" },
        callbacks: {
          // Once its drag image is taken, so that it isn't dimmed too
          onDragStart: ({ dragInput }) => {
            if (dragInput !== "pointer") setTimeout(() => (dragged = true));
          },
          onDragEnd: () => (dragged = false),
        },
      }))}
    >
      <IconGripVertical class="size-5" />
    </span>
  {/if}
  <div class="flex items-center">
    {#if picking}
      <TicketPick
        title={item.title}
        {...picking}
        shown={hovered || picking.isSelecting}
      />
    {/if}
    <TicketCheckbox
      {item}
      label="Completed?"
      bind:completed
      onToggle={(completed) => toggleCompleted.mutate(completed)}
    />
    <div class="flex flex-col gap-1">
      <div class="flex items-center gap-1">
        {#if item.notion}
          <h3 class="text-sm font-medium text-white wrap-break-word">
            {item.title}
          </h3>
        {:else}
          <EditableText
            as="h3"
            bind:value={() => editedTitle, saveTitle}
            label={`Title of ticket "${item.title}"`}
            class="text-sm font-medium text-white wrap-break-word"
          />
        {/if}
        {#if item.description}
          <TicketDescriptionMarker ticket={item} onEdit={() => openEditModal(true)} />
        {/if}
      </div>
      {#if planning.any || itemTags.length > 0 || tasks.total > 0 || item.links.length > 0}
        <div class="flex items-center gap-4 overflow-x-auto">
          <TicketPlanningMarks planning={planning.current} />
          {#each itemTags as itemTag (itemTag.id)}
            <div class="flex items-center gap-1">
              <div
                class={["rounded-full w-2 h-2"]}
                style:background-color={itemTag.color}
              ></div>
              <span class="text-white text-xs">{itemTag.name}</span>
            </div>
          {/each}
          {#if tasks.total > 0}
            <span
              class={["tasks", tasks.done === tasks.total && "done"]}
              title={`${tasks.done} of ${tasks.total} tasks done`}
            >
              <IconCheckCircle />
              <span aria-hidden="true">{tasks.done}/{tasks.total}</span>
              <span class="sr-only">{tasks.done} of {tasks.total} tasks done</span>
            </span>
          {/if}
          {#if item.links.length > 0}
            {#if planning.any || itemTags.length > 0 || tasks.total > 0}
              <span class="links-divider" aria-hidden="true"></span>
            {/if}
            <ul class="links" aria-label="Links">
              {#each item.links as link (link.id)}
                <li class="flex">
                  <TicketLinkChip {link} ticket={item} connected={connected(link)} />
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      {/if}
    </div>
  </div>
  <div class="shrink-0">
    <div class="flex items-center gap-2">
      {#if doneBecause}
        <!-- Only suggested: just those synced with Notion are completed on their own -->
        <Button
          variant="ghost"
          size="xs"
          class="suggest-done"
          title={doneBecause.reason}
          disabled={toggleCompleted.isPending}
          onclick={() => {
            completed = true;
            toggleCompleted.mutate(true);
          }}
        >
          <IconCheckCircle />
          {doneBecause.word} · mark as done
        </Button>
      {/if}
      <!-- Where it stands on the board, until done -->
      {#if !completed}
        {#if item.urgent}
          <TicketBadge kind="urgent" />
        {/if}
        {#if item.startedAt}
          <TicketBadge
            kind="doing"
            title={`Started: ${formatDateTime(item.startedAt)}`}
          />
        {/if}
      {/if}
      <NotionPeople ticket={item} />
      {#if item.assignee}
        <TicketAssignee assignee={item.assignee} />
      {/if}
      {#if item.estimate}
        <div class="flex items-center gap-1 text-white">
          {#if item.estimate.unit === "minutes"}
            <IconClock />
          {/if}
          <span class="text-sm">{formatEstimates([item.estimate])}</span>
        </div>
      {/if}
      {#if scope.kind === "chantier"}
        <OpenInNotionButton ticket={item} />
      {/if}
      <Button
        variant="ghost"
        bind:ref={menuButton}
        aria-haspopup="menu"
        aria-expanded={openedDropdownMenu}
        onclick={() => (openedDropdownMenu = true)}
      >
        <IconEllipsisVertical />
      </Button>
      <TicketDropdownMenu
        bind:open={openedDropdownMenu}
        anchor={menuButton}
        {item}
        {scope}
        {tags}
        onEdit={() => openEditModal(false)}
      />
    </div>
  </div>
</li>
<!-- Only while shown. Out of the line, which handles dragging. -->
{#if showEditModal}
  <TicketUpsertModal
    bind:show={showEditModal}
    existing={item}
    focusDescription={editingDescription}
  />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  /* A `Button`, restyled through its line as it's another component's element: more specific than its own rules */
  .ticket-item :global(.suggest-done) {
    @apply inline-flex h-6.5 shrink-0 items-center gap-1.5 rounded-md border-0 px-2.5 py-0;
    @apply bg-purple-400/16 text-xs/4 font-semibold text-purple-200 ring-1 ring-purple-400/35 ring-inset;
    @apply transition-colors disabled:cursor-default disabled:opacity-60 focus-visible:outline-offset-0;

    /* Highlighted when hovered, even disabled, but not when pressed */
    &:enabled:active {
      @apply bg-purple-400/16;
    }
    &:enabled:hover,
    &:disabled:hover {
      @apply hover:bg-purple-400/25;
    }

    > :global(svg) {
      @apply size-3.5;
    }
  }

  .ticket-item {
    /* Room on the left for the drag handle, kept without it (e.g. while filtered) so that rows never shift */
    @apply relative flex items-center justify-between gap-1 py-3 pr-4 pl-7.5 rounded-lg;
    @apply border border-slate-600 bg-slate-800;
    @apply transition-colors;
    /* Rather than `:hover`: see `hovered` */
    &.hovered {
      @apply border-slate-400 bg-slate-600;
    }
    &.completed {
      @apply border-gray-700 bg-gray-900;
      &.hovered {
        @apply bg-gray-700;
      }
    }
    &.picked {
      @apply border-pink-400/70 bg-[color-mix(in_oklab,var(--color-slate-800),var(--color-pink-500)_16%)];
      &.hovered {
        @apply bg-[color-mix(in_oklab,var(--color-slate-700),var(--color-pink-500)_22%)];
      }
    }
    &.dragged {
      @apply opacity-40;
    }
  }

  /* In the row's padding, before the checkbox: shown with the row's hover, or when focused. Centered on the checkbox
     rather than the row: `FieldCheckbox` keeps its box 2px lower, on its label's first line, even with the label hidden. */
  .drag-handle {
    @apply absolute top-[calc(50%+2px)] left-1.5 flex h-8 w-5 -translate-y-1/2 cursor-grab items-center justify-center rounded-md;
    @apply text-slate-500 opacity-0 transition-opacity hover:text-slate-200;
    @apply focus:not-focus-visible:outline-hidden focus-visible:opacity-100 focus-visible:outline-2 focus-visible:outline-blue-500;
    .ticket-item.hovered &,
    &:global(.grabbed) {
      @apply opacity-100;
    }
  }

  /* Where a dragged ticket would go: a line centered in the gap above or below the row (the list's `gap-1.5`, past the
     row's border). The library draws it; only its look is the app's. */
  .ticket-item:global(.drop-before)::before,
  .ticket-item:global(.drop-after)::after {
    @apply h-0.5 rounded-full bg-pink-400;
  }
  .ticket-item:global(.drop-before)::before {
    @apply top-[-5px];
  }
  .ticket-item:global(.drop-after)::after {
    @apply bottom-[-5px];
  }
  /* Not around the dragged ticket itself, where dropping it changes nothing */
  .ticket-item.dragged:global(.drop-before)::before,
  .ticket-item.dragged:global(.drop-after)::after {
    @apply hidden;
  }

  /* Between the tags and the links, which are told apart at a glance */
  .links-divider {
    @apply -mx-1 h-3.5 w-px shrink-0 bg-white/10;
  }

  .links {
    @apply flex shrink-0 items-center gap-1.5;
  }

  /* Its description's tasks done, as a chip like its links, in the notes' accent; muted once all done */
  .tasks {
    @apply inline-flex h-5 shrink-0 items-center gap-1 rounded-md bg-white/5 px-1.5 ring-1 ring-white/10 ring-inset;
    @apply text-xs/4 font-medium text-slate-300 tabular-nums;
    > :global(svg) {
      @apply size-3 text-pink-400;
    }
    &.done {
      @apply text-slate-400;
      > :global(svg) {
        @apply text-slate-400;
      }
    }
  }
</style>
