<script lang="ts">
import type { UUID } from "node:crypto";
import { createQuery } from "@tanstack/svelte-query";
import { taskProgress } from "#core/markdown";
import type { Tag } from "#domains/tags";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import Icon from "#shared/ui/atoms/Icon.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import { contextMenu } from "#shared/ui/behaviors/contextMenu.ts";
import IconClock from "#shared/ui/icons/IconClock.svelte";
import IconEllipsisVertical from "#shared/ui/icons/IconEllipsisVertical.svelte";
import IconPlay from "#shared/ui/icons/IconPlay.svelte";
import TagLabel from "#shared/ui/molecules/TagLabel.svelte";
import KanbanCard from "#shared/ui/organisms/KanbanCard.svelte";
import Draggable from "#shared/ui/wrappers/Draggable.svelte";
import DropZone from "#shared/ui/wrappers/DropZone.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { formatDateTime } from "#shared/utils/timestamps.ts";
import { createToggleTicketMutation } from "../../api/mutations";
import { linkProvider } from "../../links/model/links";
import type { TicketLink } from "../../links/model/types";
import TicketLinkChip from "../../links/ui/TicketLinkChip.svelte";
import { formatEstimates } from "../../model/estimates";
import type { Placement, Ticket, TicketScope } from "../../model/types";
import { createTicketPlanning } from "../../state/planningGroups.svelte";
import { peopleOf } from "../../sync/model/synced";
import NotionPeople from "../../sync/ui/NotionPeople.svelte";
import OpenInNotionButton from "../../sync/ui/OpenInNotionButton.svelte";
import TicketAssignee from "../../ui/TicketAssignee.svelte";
import TicketBadge from "../../ui/TicketBadge.svelte";
import TicketCheckbox from "../../ui/TicketCheckbox.svelte";
import TicketDescriptionMarker from "../../ui/TicketDescriptionMarker.svelte";
import TicketDropdownMenu from "../../ui/TicketDropdownMenu.svelte";
import TicketPlanningMarks from "../../ui/TicketPlanningMarks.svelte";
import TicketTasks from "../../ui/TicketTasks.svelte";
import TicketUpsertModal from "../../ui/TicketUpsertModal.svelte";
import {
  type BoardColumn,
  COLUMN_TITLES,
  formatStarted,
  otherColumns,
} from "../model/board";
import { BOARD_DROP_GROUP } from "./dragging";

type BoardCardProps = {
  item: Ticket;
  /** The view the board is of. */
  scope: TicketScope;
  tags: readonly Tag[];
  /** Its column: in Doing, it also tells since when it was started, and whether it's urgent. */
  column: BoardColumn;
  /** Set to let tickets be dropped on it, right before or after it: called with each one dropped. */
  onDrop?: (droppedId: Ticket["id"], placement: Placement) => void;
  /** Moves it to another column, from its menu. */
  onMove: (column: BoardColumn) => void;
};
const { item, scope, tags, column, onDrop, onMove }: BoardCardProps = $props();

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

// Follows the server state, but is checked/unchecked right away on click: it then changes column once refetched
let completed = $derived(item.completed);
const toggleCompleted = createToggleTicketMutation(() => item, {
  onError: () => (completed = item.completed),
});

/** In Doing, since when: its time if today, else its day. */
const started = $derived(
  column === "doing" && item.startedAt
    ? formatStarted(item.startedAt, new Date())
    : undefined,
);
const hasMeta = $derived(
  (column === "doing" && (item.urgent || !!started)) ||
    planning.any ||
    itemTags.length > 0 ||
    taskProgress(item.description ?? "").total > 0 ||
    item.links.length > 0 ||
    !!item.estimate ||
    !!item.assignee ||
    peopleOf(item).length > 0,
);

let openedDropdownMenu = $state(false);
let menuButton = $state<HTMLElement>();

let showEditModal = $state(false);
/** Whether the edit modal was opened to edit the description: its editor is then focused. */
let editingDescription = $state(false);
const openEditModal = (description: boolean) => {
  editingDescription = description;
  showEditModal = true;
};
</script>

{#snippet leading()}
  <TicketCheckbox
    {item}
    label={`Completed: ${item.title}`}
    bind:completed
    onToggle={(completed) => toggleCompleted.mutate(completed)}
  />
{/snippet}

{#snippet actions()}
  {#if item.description}
    <TicketDescriptionMarker ticket={item} onEdit={() => openEditModal(true)} />
  {/if}
  {#if scope.kind === "chantier"}
    <OpenInNotionButton ticket={item} size="xs" />
  {/if}
  <IconButton
    icon={IconEllipsisVertical}
    label={`Actions for “${item.title}”`}
    size="xs"
    hideTooltip
    bind:ref={menuButton}
    aria-haspopup="menu"
    aria-expanded={openedDropdownMenu}
    onclick={() => (openedDropdownMenu = true)}
  />
{/snippet}

{#snippet meta()}
  <!-- The other columns tell it: Urgent is all urgent, and Done is done with -->
  {#if column === "doing" && item.urgent}
    <TicketBadge kind="urgent" />
  {/if}
  {#if started && item.startedAt}
    <Inline
      as="span"
      gap="xs"
      class="shrink-0"
      title={`Started: ${formatDateTime(item.startedAt)}`}
    >
      <Icon icon={IconPlay} tone="info" />
      <Text as="span" size="small" tone="info" weight="medium" tabular>
        Since {started}
      </Text>
    </Inline>
  {/if}
  <TicketPlanningMarks planning={planning.current} />
  {#each itemTags as { id, name, color } (id)}
    <TagLabel {name} {color} level="default" />
  {/each}
  <TicketTasks description={item.description} />
  {#if item.links.length > 0}
    <Inline as="ul" role="list" wrap aria-label="Links">
      {#each item.links as link (link.id)}
        <li class="flex min-w-0">
          <TicketLinkChip {link} ticket={item} connected={connected(link)} />
        </li>
      {/each}
    </Inline>
  {/if}
  <!-- Last, rather than next to the title, which then has the card's width -->
  {#if item.estimate}
    <Inline as="span" gap="xs" class="ml-auto shrink-0">
      {#if item.estimate.unit === "minutes"}
        <Icon icon={IconClock} tone="neutral" />
      {/if}
      <Text as="span" size="small" tabular>
        {formatEstimates([item.estimate])}
      </Text>
    </Inline>
  {/if}
  <NotionPeople ticket={item} />
  {#if item.assignee}
    <TicketAssignee assignee={item.assignee} />
  {/if}
{/snippet}

<!-- Dragged by any part but its controls (checkbox, buttons, links), or from the keyboard once focused (Space, arrows,
     Space) -->
<DropZone
  as="li"
  accepts={BOARD_DROP_GROUP}
  gap="sm"
  disabled={!onDrop}
  onDrop={({ id }, placement) => onDrop?.(id as UUID, placement)}
>
  <Draggable
    item={{ id: item.id, title: item.title }}
    group={BOARD_DROP_GROUP}
    layout="board"
  >
    {#snippet children({ dragged })}
      <KanbanCard
        title={item.title}
        completed={item.completed}
        {dragged}
        {leading}
        {actions}
        meta={hasMeta ? meta : undefined}
        data-ticket-id={item.id}
        {@attach contextMenu(() => (openedDropdownMenu = true))}
      />
    {/snippet}
  </Draggable>
  <!-- Out of the card, which handles dragging -->
  <TicketDropdownMenu
    bind:open={openedDropdownMenu}
    anchor={menuButton}
    {item}
    {scope}
    {tags}
    columns={otherColumns(item).map((other) => ({
      title: COLUMN_TITLES[other],
      onPick: () => onMove(other),
    }))}
    onEdit={() => openEditModal(false)}
  />
  <!-- Only while shown -->
  {#if showEditModal}
    <TicketUpsertModal
      bind:show={showEditModal}
      existing={item}
      focusDescription={editingDescription}
    />
  {/if}
</DropZone>
