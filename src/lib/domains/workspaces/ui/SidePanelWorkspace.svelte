<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Avatar from "#shared/ui/atoms/Avatar.svelte";
import NavItem from "#shared/ui/molecules/NavItem.svelte";
import { basename } from "#shared/utils/paths.ts";
import {
  activeWorkspaceQueryOptions,
  workspacesQueryOptions,
} from "../api/queries";
import { PREVIOUS_VERSION } from "../model/previousVersion";
import { createWorkspaceSwitch } from "../state/workspaceSwitch.svelte";
import WorkspacePicker from "./WorkspacePicker.svelte";

const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const workspace = $derived(activeWorkspace.data ?? null);
const workspaces = createQuery(() => workspacesQueryOptions);

/** What the link tells of the workspace, next to its name. */
const hint = $derived.by(() => {
  if (!workspace) return "No active workspace";
  if (workspace.previousSchema) return PREVIOUS_VERSION.label;
  return workspace.available ? basename(workspace.path) : "Unavailable";
});

const switchTo = createWorkspaceSwitch();
</script>

<!-- Without an active workspace, the link to create or pick one -->
{#if workspace && workspaces.data}
  <WorkspacePicker
    workspaces={workspaces.data}
    selected={workspace}
    onPicked={switchTo}
    class="w-full"
  />
{:else}
  {@const name = workspace?.name ?? "todai"}
  <NavItem
    as="div"
    label={name}
    {hint}
    href="/settings/workspace"
    title={workspace?.path}
  >
    {#snippet leading()}
      <Avatar {name} shape="square" size="xs" />
    {/snippet}
  </NavItem>
{/if}
