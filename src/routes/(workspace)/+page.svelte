<script lang="ts">
import { dateToTodaiDate } from "#core/time";
import type { Tag } from "#domains/tags";
import { createDayTickets, TicketPanel } from "#domains/tickets";
import SidePanel from "#shell/SidePanel.svelte";

const day = dateToTodaiDate(new Date());
// With the tags counting them, and their links' statuses
const dayTickets = createDayTickets(day);
const { tickets, tags } = dayTickets;
let selectedTagId = $state<Tag["id"] | null>(null);
</script>

<main>
  <SidePanel
    tags={tags.isLoading ? "loading" : tags.error ? "error" : dayTickets.dayTags}
    {selectedTagId}
    onSelectedTagChanged={(tagId) => (selectedTagId = tagId)}
  />
  {#if tags.isLoading}
    Loading...
  {:else if tags.error}
    Error
  {:else}
    <TicketPanel
      {day}
      {tickets}
      tags={dayTickets.dayTags}
      {selectedTagId}
      onSelectedTagChanged={(id) => (selectedTagId = id)}
      linksProblems={dayTickets.linksProblems}
    />
  {/if}
</main>

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply w-full h-full flex items-start;
  }
</style>
