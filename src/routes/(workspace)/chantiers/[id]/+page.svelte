<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { ChantierHeader, chantiersQueryOptions } from "#domains/planning";
import {
  MatchingTicketsOffer,
  openLink,
  TicketSyncSwitch,
} from "#domains/tickets";
import Link from "#shared/ui/atoms/Link.svelte";
import EmptyState from "#shared/ui/organisms/EmptyState.svelte";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import PlanningPage from "#shell/PlanningPage.svelte";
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
    {#snippet header({ actions, progress, lit, spot })}
      <ChantierHeader
        {chantier}
        onOpen={openLink}
        {actions}
        {progress}
        {lit}
        {spot}
      />
      <TicketSyncSwitch kind="chantier" group={chantier} class="mx-6 mt-4" />
      <MatchingTicketsOffer {chantier} class="mx-6 mt-4" />
    {/snippet}
  </PlanningPage>
{:else}
  {#if chantiers.data}
    <EmptyState title="This chantier doesn't exist anymore" level={1} hint="Its tickets, if any, were kept.">
      {#snippet actions()}
        <Link href={resolve("/(workspace)/chantiers")}>All the chantiers</Link>
      {/snippet}
    </EmptyState>
  {:else if chantiers.isError}
    <ErrorState title="Could not load this chantier" />
  {:else}
    <LoadingState label="Loading the chantier…" />
  {/if}
{/each}
