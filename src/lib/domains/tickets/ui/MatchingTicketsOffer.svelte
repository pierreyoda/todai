<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { ClassValue } from "svelte/elements";
import type { Chantier } from "#domains/planning";
import IconInbox from "#shared/ui/icons/IconInbox.svelte";
import { createAddMatchingTicketsMutation } from "../api/mutations";
import { matchingTicketsQueryOptions } from "../api/queries";
import { ticketSyncQueryOptions } from "../sync/api/queries";
import TicketsOffer from "./TicketsOffer.svelte";

/**
 * Offers to add to `chantier` the tickets that are of it in Notion, if any. Those that the user leaves out aren't
 * offered for it again.
 */
type MatchingTicketsOfferProps = {
  chantier: Chantier;
  class?: ClassValue;
};
const { chantier, class: extraClass }: MatchingTicketsOfferProps = $props();

const sync = createQuery(() =>
  ticketSyncQueryOptions({ kind: "chantier", id: chantier.id }),
);
/** Once synced, each page already has its ticket in the chantier. */
const isOffered = $derived(!!chantier.notion && !!sync.data && !sync.data.isOn);
const matching = createQuery(() => ({
  ...matchingTicketsQueryOptions(chantier.id),
  enabled: isOffered,
}));
const tickets = $derived(isOffered ? (matching.data ?? []) : []);
const add = createAddMatchingTicketsMutation(() => chantier);
</script>

{#if tickets.length > 0}
  <TicketsOffer
    {tickets}
    label="Tickets of this chantier in Notion"
    title={tickets.length === 1
      ? "1 ticket belongs to this chantier in Notion"
      : `${tickets.length} tickets belong to this chantier in Notion`}
    detail={tickets.length === 1
      ? "it keeps its day and its sprint"
      : "they keep their day and their sprint"}
    verb="Add"
    verbAll="Add all"
    leftFor="this chantier"
    isPending={add.isPending}
    error={add.isError ? `Could not add them: ${String(add.error)}` : undefined}
    onPicked={(added, refused) => add.mutateAsync({ added, refused })}
    class={extraClass}
  >
    {#snippet icon()}
      <IconInbox />
    {/snippet}
  </TicketsOffer>
{/if}
