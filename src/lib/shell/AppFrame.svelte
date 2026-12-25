<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import { workspacesQueryOptions } from "#domains/workspaces";
import AppShell from "#shared/ui/wrappers/AppShell.svelte";
import SidePanel from "./SidePanel.svelte";

/** The side panel, the same from a page to the next, and the current page beside it. */
type AppFrameProps = {
  children: Snippet;
};
const { children }: AppFrameProps = $props();

// Without any yet, there is nothing to navigate to: the user creates one first
const workspaces = createQuery(() => workspacesQueryOptions);
const hasWorkspaces = $derived((workspaces.data?.length ?? 0) > 0);
</script>

{#snippet sidebar()}
  {#if hasWorkspaces}
    <SidePanel />
  {/if}
{/snippet}

<AppShell {sidebar}>{@render children()}</AppShell>
