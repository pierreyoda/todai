<script lang="ts">
import type { Tag } from "#domains/tags";
import {
  createScopeTickets,
  TicketPanel,
  type TicketScope,
} from "#domains/tickets";
import SidePanel from "#shell/SidePanel.svelte";

/** The incomplete tickets planned neither on a day nor in a sprint. */
const scope: TicketScope = { kind: "backlog" };
// With the tags counting them, and their links' statuses
const backlog = createScopeTickets(scope);
const { tickets, tags } = backlog;
let selectedTagId = $state<Tag["id"] | null>(null);
</script>

<main>
  <SidePanel
    tags={tags.isLoading ? "loading" : tags.error ? "error" : backlog.scopeTags}
    {selectedTagId}
    onSelectedTagChanged={(tagId) => (selectedTagId = tagId)}
  />
  {#if tags.isLoading}
    Loading...
  {:else if tags.error}
    Error
  {:else}
    <TicketPanel
      {scope}
      {tickets}
      tags={backlog.scopeTags}
      {selectedTagId}
      onSelectedTagChanged={(id) => (selectedTagId = id)}
      linksProblems={backlog.linksProblems}
    />
  {/if}
</main>

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply w-full h-full flex items-start;
  }
</style>
