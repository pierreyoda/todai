<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import { workspacesQueryOptions } from "#domains/workspaces";
import { keepFocus } from "#shared/ui/behaviors/keepFocus.ts";
import AppShell from "#shared/ui/wrappers/AppShell.svelte";
import Palette from "./palette/Palette.svelte";
import SidePanel from "./SidePanel.svelte";

/** The side panel, the same from a page to the next, and the current page beside it. */
type AppFrameProps = {
  children: Snippet;
};
const { children }: AppFrameProps = $props();

// Without any yet, there is nothing to navigate to: the user creates one first
const workspaces = createQuery(() => workspacesQueryOptions);
const hasWorkspaces = $derived((workspaces.data?.length ?? 0) > 0);

// A completed ticket goes to another list, or to another column
$effect(() =>
  keepFocus({
    sameAs: (item) => {
      const ticket = item.matches("[data-ticket-id]")
        ? item
        : item.querySelector("[data-ticket-id]");
      const id = ticket?.getAttribute("data-ticket-id");
      return id ? `[data-ticket-id="${CSS.escape(id)}"]` : undefined;
    },
  }),
);
</script>

{#snippet sidebar()}
  {#if hasWorkspaces}
    <SidePanel />
  {/if}
{/snippet}

<AppShell {sidebar}>{@render children()}</AppShell>
<Palette disabled={!hasWorkspaces} />
