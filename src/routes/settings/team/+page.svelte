<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { dateToTodaiDate } from "#core/time";
import { PeopleSettings } from "#domains/people";
import {
  chantiersQueryOptions,
  completedPercent,
  sprintsQueryOptions,
} from "#domains/planning";
import { sprintToOpen } from "#domains/recap";
import { TeamSettings } from "#domains/team";
import { activeWorkspaceQueryOptions } from "#domains/workspaces";
import Link from "#shared/ui/atoms/Link.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import { resolve } from "$app/paths";

const workspace = createQuery(() => activeWorkspaceQueryOptions);
const sprints = createQuery(() => sprintsQueryOptions);
const chantiers = createQuery(() => chantiersQueryOptions);
/** All at once: each query only tells the changes of what was read of it. */
const planning = $derived.by(() => {
  const all = { sprints: sprints.data, chantiers: chantiers.data };
  if (!all.sprints || !all.chantiers) return undefined;
  const today = dateToTodaiDate(new Date());
  return {
    sprint: sprintToOpen(all.sprints, today) ?? null,
    chantiers: all.chantiers.map((chantier) => ({
      id: chantier.id,
      name: chantier.name,
      isDismissed: chantier.isDismissed,
      percent: completedPercent(chantier),
    })),
  };
});
const error = $derived(sprints.error ?? chantiers.error);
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
      {#if planning}
        <PeopleSettings {...planning} />
      {:else if error}
        <ErrorBanner title="Could not load the people" {error} />
      {/if}
    </TeamSettings>
  {/key}
{:else}
  <Text level="muted" class="m-auto">
    No workspace is open: <Link href={resolve("/settings/workspace")}>open one</Link> first.
  </Text>
{/if}
