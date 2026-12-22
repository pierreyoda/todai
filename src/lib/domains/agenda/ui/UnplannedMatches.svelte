<script lang="ts">
import { createQuery, keepPreviousData } from "@tanstack/svelte-query";
import type { Day } from "#core/time";
import type { Tag } from "#domains/tags";
import { TicketSummaryItem, ticketsByIdsQueryOptions } from "#domains/tickets";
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
  <p class="status">Loading…</p>
{:else if tickets.isError}
  <p class="status error" role="alert">{String(tickets.error)}</p>
{:else}
  <ul>
    {#each shownTickets as item (item.id)}
      {@const match = matches.tickets.get(item.id)}
      <TicketSummaryItem
        {item}
        {tags}
        {selectedTagId}
        {today}
        titleParts={match?.title}
        excerptParts={match?.excerpt}
        titleOpens
      />
    {/each}
  </ul>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  ul {
    @apply flex flex-col pl-6;
  }

  .status {
    @apply px-2 py-1.5 pl-8 text-sm text-slate-400;
  }

  .error {
    @apply text-red-400;
  }
</style>
