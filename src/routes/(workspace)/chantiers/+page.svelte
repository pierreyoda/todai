<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";

import { NotionConnectModal } from "#domains/integrations";
import {
  ChantierOverview,
  chantiersQueryOptions,
  NotionImportModal,
} from "#domains/planning";
import { teamQueryOptions } from "#domains/team";
import { activeWorkspaceQueryOptions } from "#domains/workspaces";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import SidePanel from "#shell/SidePanel.svelte";

const chantiers = createQuery(() => chantiersQueryOptions);
const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const workspace = $derived(activeWorkspace.data);
const team = createQuery(() => teamQueryOptions);

let connecting = $state(false);
let importing = $state(false);
/** What the import window opens with. */
let opening = $state<{ pageIds?: string[]; startsWithSetup?: boolean }>({});
/** Asks to connect Notion first, if the workspace isn't. */
const startImport = (how: typeof opening) => {
  opening = how;
  if (workspace?.notion) importing = true;
  else connecting = true;
};
</script>

<main>
  <SidePanel />
  {#if chantiers.data}
    <ChantierOverview
      chantiers={chantiers.data}
      userId={workspace?.notion?.userId}
      onImport={(pageIds) => startImport({ pageIds })}
      onSetup={() => startImport({ startsWithSetup: true })}
    />
  {:else}
    <LoadingState state={chantiers.isError ? "error" : "loading"}>
      {#snippet loading()}
        Loading the chantiers...
      {/snippet}
      {#snippet error()}
        Could not load the chantiers.
      {/snippet}
    </LoadingState>
  {/if}
</main>
{#if workspace}
  <NotionConnectModal
    bind:show={connecting}
    {workspace}
    onConnected={() => (importing = true)}
  />
  {#if importing && workspace.notion}
    <NotionImportModal
      bind:show={importing}
      userId={workspace.notion.userId}
      team={team.data?.name}
      {...opening}
    />
  {/if}
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply flex h-full w-full;
  }
</style>
