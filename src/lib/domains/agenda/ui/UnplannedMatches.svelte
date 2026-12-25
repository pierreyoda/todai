<script lang="ts">
import { createQuery, keepPreviousData } from "@tanstack/svelte-query";
import type { Day } from "#core/time";
import type { Tag } from "#domains/tags";
import { TicketSummaryItem, ticketsByIdsQueryOptions } from "#domains/tickets";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import List from "#shared/ui/organisms/List.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import type { CalendarMatches } from "../model/search";

/** The tickets matching a search that have no day, so that are in no month: selecting one opens it. */
type UnplannedMatchesProps = {
  matches: CalendarMatches;
  tags: readonly Tag[];
  selectedTagId: Tag["id"] | null;
  today: Day;
};
const { matches, tags, selectedTagId, today }: UnplannedMatchesProps = $props();

const tickets = createQuery(() => ({
  ...ticketsByIdsQueryOptions(matches.withoutDay),
  // Rather than loading at each letter typed
  placeholderData: keepPreviousData,
}));
/** Without the ones of the previous search, nor the ones planned since: about to be searched again. */
const shownTickets = $derived(
  (tickets.data ?? []).filter(
    ({ id, day }) => day === null && matches.tickets.has(id),
  ),
);
</script>

{#if tickets.isPending}
  <LoadingState size="sm" class="ml-8" />
{:else if tickets.isError}
  <InlineMessage tone="danger" variant="plain" class="my-1.5 ml-8">
    {String(tickets.error)}
  </InlineMessage>
{:else}
  <List items={shownTickets} class="ml-6">
    {#snippet item(ticket)}
      {@const match = matches.tickets.get(ticket.id)}
      <TicketSummaryItem
        item={ticket}
        {tags}
        {selectedTagId}
        {today}
        titleParts={match?.title}
        excerptParts={match?.excerpt}
        titleOpens
      />
    {/snippet}
  </List>
{/if}
