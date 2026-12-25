<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import {
  activeWorkspaceQueryOptions,
  WorkspaceSettings,
  workspacesQueryOptions,
} from "#domains/workspaces";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import SidePanel from "#shell/SidePanel.svelte";

const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const workspaces = createQuery(() => workspacesQueryOptions);
const hasWorkspaces = $derived((workspaces.data?.length ?? 0) > 0);
</script>

<main>
  {#if hasWorkspaces}
    <SidePanel />
  {/if}
  {#if activeWorkspace === undefined || workspaces.data === undefined}
    {#if activeWorkspace.isError || workspaces.isError}
      <ErrorState title="Could not load the Workspaces" />
    {:else}
      <LoadingState label="Loading the Workspaces…" />
    {/if}
  {:else}
    <WorkspaceSettings
      activeWorkspace={activeWorkspace.data ?? null}
      workspaces={workspaces.data}
    />
  {/if}
</main>

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply w-full h-full flex;
  }
</style>
