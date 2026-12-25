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
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import PlanningPage from "#shell/PlanningPage.svelte";
import SidePanel from "#shell/SidePanel.svelte";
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
  <main>
    <SidePanel />
    {#if sprints.data}
      <div class="missing">
        <h1 class="title">This sprint doesn't exist anymore</h1>
        <p>Its tickets, if any, were kept.</p>
        <a class="link" href={resolve("/(workspace)/sprints")}>All the sprints</a>
      </div>
    {:else}
      <LoadingState state={sprints.isError ? "error" : "loading"}>
        {#snippet loading()}
          Loading the sprint...
        {/snippet}
        {#snippet error()}
          Could not load this sprint.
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
