<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { IntegrationsSettings } from "#domains/integrations";
import { pickedWorkspace, workspacesQueryOptions } from "#domains/workspaces";
import Link from "#shared/ui/atoms/Link.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import { resolve } from "$app/paths";
import { page } from "$app/state";

const workspaces = createQuery(() => workspacesQueryOptions);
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
  <IntegrationsSettings workspaces={workspaces.data} {workspace} />
{:else}
  <Text level="muted" class="m-auto">
    No workspaces to connect yet: <Link href={resolve("/settings/workspace")}>create one</Link>
    first.
  </Text>
{/if}
