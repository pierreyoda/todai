<script lang="ts">
import type { Snippet } from "svelte";
import type { Tag } from "#domains/tags";
import {
  createScopeTickets,
  TicketBoard,
  TicketPanel,
  type TicketScope,
} from "#domains/tickets";
import IconBars3BottomLeft from "#shared/ui/icons/IconBars3BottomLeft.svelte";
import IconClipboardDocumentCheck from "#shared/ui/icons/IconClipboardDocumentCheck.svelte";
import SidePanel from "./SidePanel.svelte";
import { ticketsView } from "./ticketsView.svelte";

/** The page of a sprint, or of a chantier: what it is, then its tickets, as a list or as a board. */
type PlanningPageProps = {
  /** Set once: another one's page must be another component. */
  scope: TicketScope;
  /** What it is, with the buttons it's given: how to show its tickets. */
  header: Snippet<[Snippet]>;
};
const { scope, header }: PlanningPageProps = $props();

// With the tags counting them, and their links' statuses
// svelte-ignore state_referenced_locally: set once
const scopeTickets = createScopeTickets(scope);
const { tickets, tags } = scopeTickets;
let selectedTagId = $state<Tag["id"] | null>(null);

const View = $derived(
  ticketsView.current === "board" ? TicketBoard : TicketPanel,
);
</script>

{#snippet viewToggle()}
  <div class="views" role="group" aria-label="Show the tickets as">
    <button
      type="button"
      class="view"
      aria-pressed={ticketsView.current === "list"}
      onclick={() => (ticketsView.current = "list")}
    >
      <IconBars3BottomLeft />
      List
    </button>
    <button
      type="button"
      class="view"
      aria-pressed={ticketsView.current === "board"}
      onclick={() => (ticketsView.current = "board")}
    >
      <IconClipboardDocumentCheck />
      Board
    </button>
  </div>
{/snippet}

<main>
  <SidePanel
    tags={tags.isLoading ? "loading" : tags.error ? "error" : scopeTickets.scopeTags}
    {selectedTagId}
    onSelectedTagChanged={(tagId) => (selectedTagId = tagId)}
  />
  <div class="content">
    {@render header(viewToggle)}
    <div class="tickets">
      {#if tags.isLoading}
        Loading...
      {:else if tags.error}
        Error
      {:else}
        <View
          {scope}
          {tickets}
          tags={scopeTickets.scopeTags}
          {selectedTagId}
          onSelectedTagChanged={(id) => (selectedTagId = id)}
          linksProblems={scopeTickets.linksProblems}
        />
      {/if}
    </div>
  </div>
</main>

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply flex h-full w-full items-start;
  }

  .content {
    @apply flex h-full min-w-0 flex-1 flex-col;
  }

  .tickets {
    @apply flex min-h-0 flex-1;
  }

  .views {
    @apply flex rounded-lg bg-white/5 p-0.5 ring-1 ring-white/10 ring-inset;
  }

  .view {
    @apply flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-2.5 text-xs font-medium text-slate-400 transition-colors hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
    &[aria-pressed="true"] {
      @apply bg-white/10 text-white;
    }
    > :global(svg) {
      @apply size-4;
    }
  }
</style>
