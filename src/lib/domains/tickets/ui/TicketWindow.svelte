<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { ticketsByIdsQueryOptions } from "../api/queries";
import type { Ticket } from "../model/types";
import TicketUpsertModal from "./TicketUpsertModal.svelte";

/** The window of a ticket that's only known by its ID, for the pages that don't have all of it. */
type TicketWindowProps = {
  id: Ticket["id"];
  onClose: () => void;
};
const { id, onClose }: TicketWindowProps = $props();

const tickets = createQuery(() => ticketsByIdsQueryOptions([id]));
const ticket = $derived(tickets.data?.find((it) => it.id === id));

$effect(() => {
  // Deleted in the meantime
  if (tickets.isSuccess && !ticket) onClose();
});
</script>

{#if ticket}
  <TicketUpsertModal
    bind:show={() => true, (show) => !show && onClose()}
    existing={ticket}
  />
{/if}
