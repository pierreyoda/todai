<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { dateToTodaiDate } from "#core/time";
import { NotionConnectModal } from "#domains/integrations";
import {
  SprintOverview,
  SprintsNotionModal,
  sprintsQueryOptions,
  unfinishedSprint,
} from "#domains/planning";
import { teamQueryOptions } from "#domains/team";
import { NextSprintSync, SprintEndOffer, SprintOffers } from "#domains/tickets";
import { activeWorkspaceQueryOptions } from "#domains/workspaces";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import SidePanel from "#shell/SidePanel.svelte";

const sprints = createQuery(() => sprintsQueryOptions);
const unfinished = $derived(
  unfinishedSprint(sprints.data ?? [], dateToTodaiDate(new Date())),
);
const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const workspace = $derived(activeWorkspace.data);
const team = createQuery(() => teamQueryOptions);

let connecting = $state(false);
let settingUp = $state(false);
/** Asks to connect Notion first, if the workspace isn't. */
const startSetup = () => {
  if (workspace?.notion) settingUp = true;
  else connecting = true;
};
</script>

<main>
  <SidePanel />
  {#if sprints.data}
    <SprintOverview
      sprints={sprints.data}
      isConnected={!!workspace?.notion}
      onSetup={startSetup}
    >
      <NextSprintSync />
      <!-- A list of one at most: each offer keeps its own sprint, even while it goes away once accepted -->
      {#each unfinished ? [unfinished] : [] as sprint (sprint.id)}
        <SprintEndOffer {sprint} />
      {/each}
      <SprintOffers ended={unfinished} />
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
{#if workspace}
  <NotionConnectModal
    bind:show={connecting}
    {workspace}
    onConnected={() => (settingUp = true)}
  />
  {#if settingUp && workspace.notion}
    <SprintsNotionModal bind:show={settingUp} team={team.data?.name} />
  {/if}
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply flex h-full w-full;
  }
</style>
