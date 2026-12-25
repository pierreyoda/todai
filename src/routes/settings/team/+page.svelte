<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { RecapPeopleSettings } from "#domains/recap";
import { TeamSettings } from "#domains/team";
import { activeWorkspaceQueryOptions } from "#domains/workspaces";
import Link from "#shared/ui/atoms/Link.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import { resolve } from "$app/paths";

const workspace = createQuery(() => activeWorkspaceQueryOptions);
</script>

{#if workspace.data === undefined}
  {#if workspace.isError}
    <ErrorState title="Could not load the Workspace" />
  {:else}
    <LoadingState label="Loading the Workspace…" />
  {/if}
{:else if workspace.data?.available}
  <!-- Recreated for each workspace, so that outcomes (e.g. a pull request left open) don't carry over -->
  {#key workspace.data.id}
    <TeamSettings workspace={workspace.data}>
      <RecapPeopleSettings />
    </TeamSettings>
  {/key}
{:else}
  <Text level="muted" class="m-auto">
    No workspace is open: <Link href={resolve("/settings/workspace")}>open one</Link> first.
  </Text>
{/if}
