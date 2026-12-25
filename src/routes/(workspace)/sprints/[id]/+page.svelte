<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { SprintHeader, sprintsQueryOptions } from "#domains/planning";
import {
  MyTicketsProgress,
  NextSprintSync,
  openLink,
  SprintEndOffer,
  SprintOffers,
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

const sprints = createQuery(() => sprintsQueryOptions);
/** The one of this page, if it exists. */
const found = $derived(
  sprints.data?.filter(({ id }) => id === params.id) ?? [],
);
</script>

<!-- A list of one at most, by ID: started over for another one, whose page is the same, and still given its own sprint
     while it goes away once deleted -->
{#each found as sprint (sprint.id)}
  <PlanningPage scope={{ kind: "sprint", id: sprint.id }}>
    {#snippet header(viewToggle)}
      <SprintHeader {sprint} onOpen={openLink} actions={viewToggle}>
        {#snippet progress()}
          <MyTicketsProgress {sprint} />
        {/snippet}
      </SprintHeader>
      <TicketSyncSwitch kind="sprint" group={sprint} class="mx-6 mt-4" />
      <NextSprintSync {sprint} class="mx-6 mt-4" />
      <SprintEndOffer {sprint} class="mx-6 mt-4" />
      <SprintOffers {sprint} class="mx-6 mt-4" />
    {/snippet}
  </PlanningPage>
{:else}
  {#if sprints.data}
    <EmptyState title="This sprint doesn't exist anymore" level={1} hint="Its tickets, if any, were kept.">
      {#snippet actions()}
        <Link href={resolve("/(workspace)/sprints")}>All the sprints</Link>
      {/snippet}
    </EmptyState>
  {:else if sprints.isError}
    <ErrorState title="Could not load this sprint" />
  {:else}
    <LoadingState label="Loading the sprint…" />
  {/if}
{/each}
