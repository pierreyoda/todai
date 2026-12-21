<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";

import { basename } from "#shared/utils/paths.ts";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { createSwitchWorkspaceMutation } from "../api/mutations";
import {
  activeWorkspaceQueryOptions,
  workspacesQueryOptions,
} from "../api/queries";
import { PREVIOUS_VERSION } from "../model/previousVersion";
import type { Workspace } from "../model/types";
import WorkspaceAvatar from "./WorkspaceAvatar.svelte";
import WorkspacePicker from "./WorkspacePicker.svelte";

type SidePanelWorkspaceProps = {
  /** In the collapsed side panel: only the workspace's avatar then, its name as a tooltip. */
  collapsed?: boolean;
};
const { collapsed = false }: SidePanelWorkspaceProps = $props();

const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const workspace = $derived(activeWorkspace.data ?? null);
const workspaces = createQuery(() => workspacesQueryOptions);

// Stays on the current page, which then shows the other workspace's data
const switchWorkspace = createSwitchWorkspaceMutation();
const switchTo = (picked: Workspace) => {
  if (picked.isActive || switchWorkspace.isPending) return;
  if (picked.previousSchema) {
    toasts.show(
      `Can't open “${picked.name}”: ${PREVIOUS_VERSION.description}`,
      { tone: "error" },
    );
    return;
  }
  if (!picked.available) {
    toasts.show(`Can't open “${picked.name}”: its database is missing`, {
      tone: "error",
    });
    return;
  }
  switchWorkspace.mutate(picked, {
    onError: () =>
      toasts.show(`Could not switch to “${picked.name}”`, { tone: "error" }),
  });
};
</script>

<!-- Without an active workspace, the link to create or pick one -->
{#if workspace && workspaces.data}
  <WorkspacePicker
    workspaces={workspaces.data}
    selected={workspace}
    onPicked={switchTo}
    compact={collapsed}
    class="w-full"
  />
{:else}
<a
  href="/settings/workspace"
  class={["workspace", collapsed && "collapsed"]}
  title={workspace?.path}
>
  <WorkspaceAvatar name={workspace?.name} />
  <span class="details">
    <span class="name">
      <span class="sr-only">Workspace:</span>
      {workspace?.name ?? "todai"}
    </span>
    {#if !workspace}
      <span class="subtitle">No active workspace</span>
    {:else if workspace.previousSchema}
      <span class="subtitle">{PREVIOUS_VERSION.label}</span>
    {:else if !workspace.available}
      <span class="subtitle unavailable">Unavailable</span>
    {:else}
      <span class="subtitle">{basename(workspace.path)}</span>
    {/if}
  </span>
</a>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .workspace {
    /* Layout: clips what the collapsed side panel hides */
    @apply flex items-center gap-3 overflow-hidden rounded-xl p-1.5;
    /* States */
    @apply hover:bg-white/5;
    transition:
      background-color 150ms,
      padding 300ms var(--side-panel-ease);
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-500;

    /* Its avatar centered in the rail */
    &.collapsed {
      @apply p-0.5;
    }
  }

  .details {
    @apply flex min-w-0 flex-col whitespace-nowrap;
    /* See `--side-panel-fade-in` */
    transition: var(--side-panel-fade-in);
    .collapsed & {
      /* Not truncated while collapsing: it slides under the link's edge */
      @apply shrink-0 opacity-0;
      transition: var(--side-panel-fade-out);
    }
    .name {
      @apply truncate text-sm font-semibold text-white;
    }
    .subtitle {
      @apply truncate text-xs text-slate-400;
      &.unavailable {
        @apply text-red-400;
      }
    }
  }
</style>
