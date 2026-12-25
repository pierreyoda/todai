<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { RecapPeopleSettings } from "#domains/recap";
import { TeamSettings } from "#domains/team";
import {
  activeWorkspaceQueryOptions,
  workspacesQueryOptions,
} from "#domains/workspaces";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import SidePanel from "#shell/SidePanel.svelte";

const workspaces = createQuery(() => workspacesQueryOptions);
const hasWorkspaces = $derived((workspaces.data?.length ?? 0) > 0);
const workspace = createQuery(() => activeWorkspaceQueryOptions);
</script>

<main>
  {#if hasWorkspaces}
    <SidePanel />
  {/if}
  {#if workspace.data === undefined}
    <LoadingState state={workspace.isError ? "error" : "loading"}>
      {#snippet loading()}
        Loading the Workspace...
      {/snippet}
      {#snippet error()}
        Could not load the Workspace.
      {/snippet}
    </LoadingState>
  {:else if workspace.data?.available}
    <!-- Recreated for each workspace, so that outcomes (e.g. a pull request left open) don't carry over -->
    {#key workspace.data.id}
      <TeamSettings workspace={workspace.data}>
        <RecapPeopleSettings />
      </TeamSettings>
    {/key}
  {:else}
    <p class="no-workspace">
      No workspace is open: <a href="/settings/workspace">open one</a> first.
    </p>
  {/if}
</main>

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply w-full h-full flex;
  }

  .no-workspace {
    @apply m-auto text-sm text-slate-400;
    a {
      @apply font-medium text-pink-400 underline underline-offset-2 hover:text-pink-300;
    }
  }
</style>
