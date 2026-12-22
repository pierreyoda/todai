<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { dateToTodaiDate } from "#core/time";
import {
  SprintOverview,
  sprintsQueryOptions,
  unfinishedSprint,
} from "#domains/planning";
import { SprintEndOffer } from "#domains/tickets";
import LoadingState from "#shared/ui/LoadingState.svelte";
import SidePanel from "#shell/SidePanel.svelte";

const sprints = createQuery(() => sprintsQueryOptions);
const unfinished = $derived(
  unfinishedSprint(sprints.data ?? [], dateToTodaiDate(new Date())),
);
</script>

<main>
  <SidePanel />
  {#if sprints.data}
    <SprintOverview sprints={sprints.data}>
      <!-- A list of one at most: each offer keeps its own sprint, even while it goes away once accepted -->
      {#each unfinished ? [unfinished] : [] as sprint (sprint.id)}
        <SprintEndOffer {sprint} />
      {/each}
    </SprintOverview>
  {:else}
    <LoadingState state={sprints.isError ? "error" : "loading"}>
      {#snippet loading()}
        Loading the sprints...
      {/snippet}
      {#snippet error()}
        Could not load the sprints.
      {/snippet}
    </LoadingState>
  {/if}
</main>

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply flex h-full w-full;
  }
</style>
