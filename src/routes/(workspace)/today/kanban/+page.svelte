<script lang="ts">
import { dateToTodaiDate } from "#core/time";
import type { Tag } from "#domains/tags";
import {
  createScopeTickets,
  TicketBoard,
  type TicketScope,
} from "#domains/tickets";
import SidePanel from "#shell/SidePanel.svelte";

// Fixed once opened, like the list's: left open past midnight, it's still the board of the day it was opened
const scope: TicketScope = {
  kind: "day",
  day: dateToTodaiDate(new Date()),
};
// With the tags counting them, and their links' statuses
const dayTickets = createScopeTickets(scope);
const { tickets, tags } = dayTickets;
let selectedTagId = $state<Tag["id"] | null>(null);
</script>

<main>
  <SidePanel
    tags={tags.isLoading ? "loading" : tags.error ? "error" : dayTickets.scopeTags}
    {selectedTagId}
    onSelectedTagChanged={(tagId) => (selectedTagId = tagId)}
  />
  {#if tags.isLoading}
    Loading...
  {:else if tags.error}
    Error
  {:else}
    <TicketBoard
      {scope}
      {tickets}
      tags={dayTickets.scopeTags}
      {selectedTagId}
      onSelectedTagChanged={(id) => (selectedTagId = id)}
      linksProblems={dayTickets.linksProblems}
    />
  {/if}
</main>

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply flex h-full w-full items-start;
  }
</style>
