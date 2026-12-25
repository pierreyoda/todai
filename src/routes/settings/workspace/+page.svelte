<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import {
  activeWorkspaceQueryOptions,
  WorkspaceSettings,
  workspacesQueryOptions,
} from "#domains/workspaces";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";

const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const workspaces = createQuery(() => workspacesQueryOptions);
// Both read at once: a query only tells about what was read from it, and a test would stop at the first one
const loaded = $derived.by(() => {
  const [active, all] = [activeWorkspace.data, workspaces.data];
  return active !== undefined && all !== undefined
    ? { active, all }
    : undefined;
});
</script>

{#if !loaded}
  {#if activeWorkspace.isError || workspaces.isError}
    <ErrorState title="Could not load the Workspaces" />
  {:else}
    <LoadingState label="Loading the Workspaces…" />
  {/if}
{:else}
  <WorkspaceSettings
    activeWorkspace={loaded.active}
    workspaces={loaded.all}
  />
{/if}
