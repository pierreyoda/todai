<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import {
  BackupsSettings,
  pickedWorkspace,
  workspacesQueryOptions,
} from "#domains/workspaces";
import Link from "#shared/ui/atoms/Link.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import { resolve } from "$app/paths";
import { page } from "$app/state";

const workspaces = createQuery(() => workspacesQueryOptions);

// E.g. picked from the workspaces page. Even without a usable active workspace: restoring one of its backups is how
// to get it back.
const workspace = $derived(
  pickedWorkspace(
    workspaces.data ?? [],
    page.url.searchParams.get("workspace"),
  ),
);
</script>

{#if workspaces.data === undefined}
  {#if workspaces.isError}
    <ErrorState title="Could not load the Workspaces" />
  {:else}
    <LoadingState label="Loading the Workspaces…" />
  {/if}
{:else if workspace}
  <BackupsSettings workspaces={workspaces.data} {workspace} />
{:else}
  <Text level="muted" class="m-auto">
    No workspaces to back up yet: <Link href={resolve("/settings/workspace")}>create one</Link>
    first.
  </Text>
{/if}
