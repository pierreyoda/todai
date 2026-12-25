<script lang="ts">
import type { Snippet } from "svelte";
import type { ProgressSpot } from "#domains/planning";
import type { Tag } from "#domains/tags";
import {
  createPointedTicket,
  createScopeTickets,
  TicketBoard,
  TicketPanel,
  type TicketScope,
} from "#domains/tickets";
import IconBars3BottomLeft from "#shared/ui/icons/IconBars3BottomLeft.svelte";
import IconClipboardDocumentCheck from "#shared/ui/icons/IconClipboardDocumentCheck.svelte";
import SegmentedControl from "#shared/ui/molecules/SegmentedControl.svelte";
import SidePanel from "./SidePanel.svelte";
import { ticketsView } from "./ticketsView.svelte";

/** The page of a sprint, or of a chantier: what it is, then its tickets, as a list or as a board. */
type PlanningPageProps = {
  /** Set once: another one's page must be another component. */
  scope: TicketScope;
  /** What it is, with the buttons it's given: how to show its tickets. Also given where the pointed ticket is, if any. */
  header: Snippet<[Snippet, ProgressSpot | undefined]>;
};
const { scope, header }: PlanningPageProps = $props();

// With the tags counting them, and their links' statuses
// svelte-ignore state_referenced_locally: set once
const scopeTickets = createScopeTickets(scope);
const { tickets, tags } = scopeTickets;
const pointed = createPointedTicket(
  () => scope,
  () => tickets.data ?? [],
);
let selectedTagId = $state<Tag["id"] | null>(null);

const VIEWS = [
  { value: "list", label: "List", icon: IconBars3BottomLeft },
  { value: "board", label: "Board", icon: IconClipboardDocumentCheck },
] as const;
const View = $derived(
  ticketsView.current === "board" ? TicketBoard : TicketPanel,
);
</script>

{#snippet viewToggle()}
  <SegmentedControl
    label="Show the tickets as"
    options={VIEWS}
    value={ticketsView.current}
    onPick={(view) => (ticketsView.current = view)}
  />
{/snippet}

<main>
  <SidePanel
    tags={tags.isLoading ? "loading" : tags.error ? "error" : scopeTickets.scopeTags}
    {selectedTagId}
    onSelectedTagChanged={(tagId) => (selectedTagId = tagId)}
  />
  <div class="content">
    {@render header(viewToggle, pointed.spot)}
    <div class="tickets" {@attach pointed.watch}>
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
</style>
