<script lang="ts">
import type { Tag } from "#domains/tags";
import { createReorderTicketMutation } from "../api/mutations";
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

<!-- Two lists, as each one is reordered on its own -->
<div class="container">
  {#if incompleteTickets.length > 0}
    <ul class="list" aria-label="To do">
      {#each shownIncomplete as item (item.id)}
        <TicketLineItem
          {item}
          {scope}
          {tags}
          onReorder={reorderable ? (id, placement) => reorder(item, id, placement) : undefined}
        />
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
        <TicketLineItem
          {item}
          {scope}
          {tags}
          onReorder={reorderable ? (id, placement) => reorder(item, id, placement) : undefined}
        />
      {/each}
    </ul>
    <ShowMoreTickets groups={completedGroups} />
  {/if}
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .container {
    @apply w-full h-full flex flex-col gap-1.5 p-2 overflow-y-auto;
  }

  .list {
    @apply flex flex-col gap-1.5;
  }

  .divider {
    @apply w-full h-px border-b border-slate-400 py-2 mb-4;
  }
</style>
