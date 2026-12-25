<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import { activeWorkspaceQueryOptions } from "#domains/workspaces";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import { goto } from "$app/navigation";

/**
 * Shows `children` only with a usable active workspace, whose database they query. Without one (none yet, removed, or
 * its database could not be opened), the user picks or creates one first.
 */
type ActiveWorkspaceGuardProps = {
  children: Snippet;
};
const { children }: ActiveWorkspaceGuardProps = $props();

const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const ready = $derived(activeWorkspace.data?.available === true);
$effect(() => {
  if (activeWorkspace.isSuccess && !ready) {
    goto("/settings/workspace");
  }
});
</script>

{#if ready}
  {@render children()}
{:else}
  <main>
    {#if activeWorkspace.isError}
      <ErrorState title="Could not load the Workspaces" />
    {:else}
      <LoadingState label="Loading the Workspaces…" />
    {/if}
  </main>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply flex h-full w-full;
  }
</style>
