<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { ChantierHeader, chantiersQueryOptions } from "#domains/planning";
import {
  MatchingTicketsOffer,
  openLink,
  TicketSyncSwitch,
} from "#domains/tickets";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import PlanningPage from "#shell/PlanningPage.svelte";
import SidePanel from "#shell/SidePanel.svelte";
import { resolve } from "$app/paths";
import type { PageProps } from "./$types";

const { params }: PageProps = $props();

const chantiers = createQuery(() => chantiersQueryOptions);
/** The one of this page, if it exists. */
const found = $derived(
  chantiers.data?.filter(({ id }) => id === params.id) ?? [],
);
</script>

<!-- A list of one at most, by ID: started over for another one, whose page is the same, and still given its own chantier
     while it goes away once deleted -->
{#each found as chantier (chantier.id)}
  <PlanningPage scope={{ kind: "chantier", id: chantier.id }}>
    {#snippet header(viewToggle, spot)}
      <ChantierHeader
        {chantier}
        onOpen={openLink}
        actions={viewToggle}
        {spot}
      />
      <TicketSyncSwitch kind="chantier" group={chantier} class="mx-6 mt-4" />
      <MatchingTicketsOffer {chantier} class="mx-6 mt-4" />
    {/snippet}
  </PlanningPage>
{:else}
  <main>
    <SidePanel />
    {#if chantiers.data}
      <div class="missing">
        <h1 class="title">This chantier doesn't exist anymore</h1>
        <p>Its tickets, if any, were kept.</p>
        <a class="link" href={resolve("/(workspace)/chantiers")}>All the chantiers</a>
      </div>
    {:else}
      <LoadingState state={chantiers.isError ? "error" : "loading"}>
        {#snippet loading()}
          Loading the chantier...
        {/snippet}
        {#snippet error()}
          Could not load this chantier.
        {/snippet}
      </LoadingState>
    {/if}
  </main>
{/each}

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply flex h-full w-full;
  }

  .missing {
    @apply m-auto flex flex-col items-center gap-2 p-8 text-center text-sm text-slate-400;
  }

  .title {
    @apply text-xl font-semibold text-white;
  }

  .link {
    @apply mt-2 font-medium text-pink-300 hover:text-pink-200;
  }
</style>
