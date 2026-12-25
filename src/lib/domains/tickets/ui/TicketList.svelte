<script lang="ts">
import type { Tag } from "#domains/tags";
import Divider from "#shared/ui/atoms/Divider.svelte";
import SortableList from "#shared/ui/organisms/SortableList.svelte";
import type { DraggableState } from "#shared/ui/wrappers/Draggable.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { createReorderTicketMutation } from "../api/mutations";
import { createBulkEditing } from "../bulkEdit/state/bulkEditing.svelte";
import BulkEditTool from "../bulkEdit/ui/BulkEditTool.svelte";
import SelectAllTickets from "../bulkEdit/ui/SelectAllTickets.svelte";
import type { Ticket, TicketScope } from "../model/types";
import { isLong, TicketGroups } from "../state/ticketGroups.svelte";
import ShowMoreTickets from "./ShowMoreTickets.svelte";
import TicketLineItem from "./TicketLineItem.svelte";

type TicketListProps = {
  /** The tickets of `scope` shown, in display order. */
  tickets: readonly Ticket[];
  scope: TicketScope;
  tags: readonly Tag[];
  /** Whether they can be reordered: only when all of them are shown. */
  reorderable?: boolean;
  /** Whose tickets they are, if not everyone's: see `PeopleFilter`. */
  filter?: string;
};

const {
  tickets,
  scope,
  tags,
  reorderable = false,
  filter,
}: TicketListProps = $props();

const completedTickets = $derived(tickets.filter((ticket) => ticket.completed));
const completedGroups = new TicketGroups(
  () => completedTickets,
  () => filter,
);
const incompleteTickets = $derived(
  tickets.filter((ticket) => !ticket.completed),
);

const incompleteGroups = new TicketGroups(
  () => incompleteTickets,
  () => filter,
);
const shownIncomplete = $derived(
  isLong(scope) ? incompleteGroups.shown : incompleteTickets,
);

const editing = createBulkEditing(
  () => scope,
  () => [...shownIncomplete, ...completedGroups.shown],
);
const isSelecting = $derived(editing.selection.ids.length > 0);
let width = $state(0);
let selectAll = $state<HTMLInputElement>();

const reorderTicket = createReorderTicketMutation(() => scope);
</script>

{#snippet line(item: Ticket, { dragged, handle }: DraggableState)}
  <TicketLineItem
    {item}
    {scope}
    {tags}
    {dragged}
    {handle}
    picking={editing.pickableCount > 0
      ? {
          canPick: !!item.notion,
          picked: editing.selection.has(item.id),
          isSelecting,
          onToggle: (options) => editing.selection.toggle(item.id, options),
        }
      : undefined}
  />
{/snippet}

{#snippet list(items: readonly Ticket[], label: string)}
  <SortableList
    {items}
    item={line}
    itemTitle={({ title }) => title}
    disabled={!reorderable}
    gap="sm"
    {label}
    onReorder={({ item, target, placement }) =>
      reorderTicket.mutate({ ticket: item, targetId: target.id, placement })}
  />
{/snippet}

<div
  class="relative flex min-h-0 w-full flex-1 flex-col"
  bind:clientWidth={width}
>
  {#if editing.pickableCount > 0}
    <SelectAllTickets
      selection={editing.selection}
      count={editing.pickableCount}
      bind:ref={selectAll}
    />
  {/if}
  <ScrollArea padding="sm" class="min-h-0 flex-1">
    <Stack>
      <!-- Two lists, as each one is reordered on its own -->
      {#if incompleteTickets.length > 0}
        {@render list(shownIncomplete, "To do")}
        {#if isLong(scope)}
          <ShowMoreTickets groups={incompleteGroups} />
        {/if}
      {/if}
      {#if incompleteTickets.length > 0 && completedTickets.length > 0}
        <Divider class="my-2" />
      {/if}
      {#if completedTickets.length > 0}
        {@render list(completedGroups.shown, "Completed")}
        <ShowMoreTickets groups={completedGroups} />
      {/if}
      {#if isSelecting}
        <!-- For the last ticket to scroll above the bar that floats over the list -->
        <div
          class={["shrink-0", editing.sprints.length > 0 ? "h-28" : "h-16"]}
        ></div>
      {/if}
    </Stack>
  </ScrollArea>
  <BulkEditTool {editing} {width} onCleared={() => selectAll?.focus()} />
</div>
