<script lang="ts">
import type { Tag } from "#domains/tags";
import { createReorderTicketMutation } from "../api/mutations";
import { createBulkEditing } from "../bulkEdit/state/bulkEditing.svelte";
import BulkEditTool from "../bulkEdit/ui/BulkEditTool.svelte";
import SelectAllTickets from "../bulkEdit/ui/SelectAllTickets.svelte";
import { reorderTickets, sameOrder } from "../model/order";
import type { Placement, Ticket, TicketScope } from "../model/types";
import { isLong, TicketGroups } from "../state/ticketGroups.svelte";
import ShowMoreTickets from "./ShowMoreTickets.svelte";
import TicketLineItem from "./TicketLineItem.svelte";

type TicketListProps = {
  /** The tickets of `scope` shown, in display order. */
  tickets: readonly Ticket[];
  scope: TicketScope;
  tags: readonly Tag[];
  /** Whether they can be reordered by dragging them: only when all of them are shown. */
  reorderable?: boolean;
};

const { tickets, scope, tags, reorderable = false }: TicketListProps = $props();

const completedTickets = $derived(tickets.filter((ticket) => ticket.completed));
const completedGroups = new TicketGroups(() => completedTickets);
const incompleteTickets = $derived(
  tickets.filter((ticket) => !ticket.completed),
);

const incompleteGroups = new TicketGroups(() => incompleteTickets);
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
/** Puts the ticket dropped on `target` right before or after it, among the tickets as completed as it. */
const reorder = (
  target: Ticket,
  droppedId: Ticket["id"],
  placement: Placement,
) => {
  const ticket = tickets.find(({ id }) => id === droppedId);
  if (!ticket || ticket.completed !== target.completed) return;
  // E.g. dropped on itself, or right after the one before it
  if (
    sameOrder(tickets, reorderTickets(tickets, ticket.id, target.id, placement))
  )
    return;
  reorderTicket.mutate({ ticket, targetId: target.id, placement });
};
</script>

{#snippet line(item: Ticket)}
  <TicketLineItem
    {item}
    {scope}
    {tags}
    onReorder={reorderable ? (id, placement) => reorder(item, id, placement) : undefined}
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

<div class="with-tool" bind:clientWidth={width}>
  {#if editing.pickableCount > 0}
    <SelectAllTickets
      selection={editing.selection}
      count={editing.pickableCount}
      bind:ref={selectAll}
    />
  {/if}
  <!-- Two lists, as each one is reordered on its own -->
  <div
    class={[
      "container",
      isSelecting && (editing.sprints.length > 0 ? "under-rows" : "under-bar"),
    ]}
  >
    {#if incompleteTickets.length > 0}
      <ul class="list" aria-label="To do">
        {#each shownIncomplete as item (item.id)}
          {@render line(item)}
        {/each}
      </ul>
      {#if isLong(scope)}
        <ShowMoreTickets groups={incompleteGroups} />
      {/if}
    {/if}
    {#if incompleteTickets.length > 0 && completedTickets.length > 0}
      <div class="divider" role="separator"></div>
    {/if}
    {#if completedTickets.length > 0}
      <ul class="list" aria-label="Completed">
        {#each completedGroups.shown as item (item.id)}
          {@render line(item)}
        {/each}
      </ul>
      <ShowMoreTickets groups={completedGroups} />
    {/if}
  </div>
  <BulkEditTool {editing} {width} onCleared={() => selectAll?.focus()} />
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .with-tool {
    @apply relative flex min-h-0 w-full flex-1 flex-col;
  }

  .container {
    @apply w-full min-h-0 flex-1 flex flex-col gap-1.5 p-2 overflow-y-auto;

    /* For the last ticket to scroll above the bar that floats over the list */
    &.under-bar {
      @apply pb-20;
    }

    &.under-rows {
      @apply pb-32;
    }
  }

  .list {
    @apply flex flex-col gap-1.5;
  }

  .divider {
    @apply w-full h-px border-b border-slate-400 py-2 mb-4;
  }
</style>
