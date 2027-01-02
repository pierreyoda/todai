<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import { taskProgress } from "#core/markdown";
import type { Tag } from "#domains/tags";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import Divider from "#shared/ui/atoms/Divider.svelte";
import Icon from "#shared/ui/atoms/Icon.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconCheckCircle from "#shared/ui/icons/IconCheckCircle.svelte";
import IconClock from "#shared/ui/icons/IconClock.svelte";
import IconEllipsisVertical from "#shared/ui/icons/IconEllipsisVertical.svelte";
import EditableText from "#shared/ui/molecules/EditableText.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import TagLabel from "#shared/ui/molecules/TagLabel.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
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
import type { Ticket, TicketScope } from "../model/types";
import { createTicketPlanning } from "../state/planningGroups.svelte";
import NotionPeople from "../sync/ui/NotionPeople.svelte";
import OpenInNotionButton from "../sync/ui/OpenInNotionButton.svelte";
import TicketAssignee from "./TicketAssignee.svelte";
import TicketBadge from "./TicketBadge.svelte";
import TicketCheckbox from "./TicketCheckbox.svelte";
import TicketDescriptionMarker from "./TicketDescriptionMarker.svelte";
import TicketDropdownMenu from "./TicketDropdownMenu.svelte";
import TicketPlanningMarks from "./TicketPlanningMarks.svelte";
import TicketTasks from "./TicketTasks.svelte";
import TicketUpsertModal from "./TicketUpsertModal.svelte";

type TicketLineItemProps = {
  item: Ticket;
  /** The view its list is of. */
  scope: TicketScope;
  tags: readonly Tag[];
  /** What it's reordered by, if it can be. */
  handle?: Snippet;
  /** While it's dragged. */
  dragged: boolean;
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
const { item, scope, tags, handle, dragged, picking }: TicketLineItemProps =
  $props();

let hovered = $state(false);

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

// Follows the server state too, e.g. once renamed in Notion, but is changed right away when edited.
let editedTitle = $derived(item.title);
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
let menuButton = $state<HTMLElement>();

let showEditModal = $state(false);
/** Whether the edit modal was opened to edit the description: its editor is then focused. */
let editingDescription = $state(false);
const openEditModal = (description: boolean) => {
  editingDescription = description;
  showEditModal = true;
};

const hasTasks = $derived(taskProgress(item.description ?? "").total > 0);
const isTagged = $derived(planning.any || itemTags.length > 0 || hasTasks);
</script>

{#snippet title()}
  <EditableText
    as="h3"
    bind:value={() => editedTitle, saveTitle}
    label={`Title of ticket "${item.title}"`}
    level={item.completed ? "muted" : "strong"}
    disabled={!!item.notion}
  />
{/snippet}

{#snippet leading()}
  {#if picking}
    <TicketPick
      title={item.title}
      canPick={picking.canPick}
      picked={picking.picked}
      shown={hovered || picking.isSelecting}
      onToggle={picking.onToggle}
    />
  {/if}
  <TicketCheckbox
    {item}
    label="Completed?"
    bind:completed
    onToggle={(completed) => toggleCompleted.mutate(completed)}
  />
{/snippet}

{#snippet descriptionMark()}
  <TicketDescriptionMarker ticket={item} onEdit={() => openEditModal(true)} />
{/snippet}

{#snippet detail()}
  <Inline gap="md" wrap>
    <TicketPlanningMarks planning={planning.current} />
    {#each itemTags as { id, name, color } (id)}
      <TagLabel {name} {color} level="default" />
    {/each}
    <TicketTasks description={item.description} />
    {#if item.links.length > 0}
      {#if isTagged}
        <Divider orientation="vertical" class="h-3.5 self-center" aria-hidden="true" />
      {/if}
      <Inline as="ul" role="list" wrap aria-label="Links">
        {#each item.links as link (link.id)}
          <li class="flex min-w-0">
            <TicketLinkChip {link} ticket={item} connected={connected(link)} />
          </li>
        {/each}
      </Inline>
    {/if}
  </Inline>
{/snippet}

{#snippet trailing()}
  {#if doneBecause}
    <!-- Only suggested: just those synced with Notion are completed on their own -->
    <Button
      variant="secondary"
      size="xs"
      icon={IconCheckCircle}
      title={doneBecause.reason}
      disabled={toggleCompleted.isPending}
      onclick={() => {
        completed = true;
        toggleCompleted.mutate(true);
      }}
    >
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
    <Inline as="span" gap="xs" class="shrink-0">
      {#if item.estimate.unit === "minutes"}
        <Icon icon={IconClock} tone="neutral" />
      {/if}
      <Text as="span" tabular>{formatEstimates([item.estimate])}</Text>
    </Inline>
  {/if}
{/snippet}

{#snippet actions()}
  {#if scope.kind === "chantier"}
    <OpenInNotionButton ticket={item} />
  {/if}
  <IconButton
    icon={IconEllipsisVertical}
    label={`Actions for “${item.title}”`}
    hideTooltip
    bind:ref={menuButton}
    aria-haspopup="menu"
    aria-expanded={openedDropdownMenu}
    onclick={() => (openedDropdownMenu = true)}
  />
{/snippet}

<!-- Its room on the left is kept without its handle (e.g. while filtered), so that rows never shift -->
<ListItem
  as="div"
  variant="card"
  size="lg"
  data-ticket-id={item.id}
  {title}
  {leading}
  marks={item.description ? descriptionMark : undefined}
  detail={isTagged || item.links.length > 0 ? detail : undefined}
  {trailing}
  {actions}
  showActions
  truncate={false}
  {handle}
  handleRoom
  {dragged}
  selected={picking?.picked}
  bind:hovered
/>
<TicketDropdownMenu
  bind:open={openedDropdownMenu}
  anchor={menuButton}
  {item}
  {scope}
  {tags}
  onEdit={() => openEditModal(false)}
/>
<!-- Only while shown. Out of the line, which handles dragging. -->
{#if showEditModal}
  <TicketUpsertModal
    bind:show={showEditModal}
    existing={item}
    focusDescription={editingDescription}
  />
{/if}
