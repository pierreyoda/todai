<script lang="ts">
import { createQuery, keepPreviousData } from "@tanstack/svelte-query";
import {
  peopleTicketsQueryOptions,
  TeamConstellation,
  type TeamPerson,
} from "#domains/people";
import {
  type Chantier,
  cancelledPercent,
  completedPercent,
  type Sprint,
} from "#domains/planning";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import TeamViewPanel from "./TeamViewPanel.svelte";

/** The people of the team around their chantiers, up to the sides of the page. */
type ConstellationPanelProps = {
  people: readonly TeamPerson[];
  chantiers: readonly Chantier[];
  /** Without one, it only shows the tickets of the chantiers. */
  sprint: Sprint | undefined;
  hasTeam: boolean;
};
const { people, chantiers, sprint, hasTeam }: ConstellationPanelProps =
  $props();

const tickets = createQuery(() => ({
  ...peopleTicketsQueryOptions(sprint?.id ?? null),
  // Everyone moves to their new place from one sprint to another
  placeholderData: keepPreviousData,
}));
const drawn = $derived(
  chantiers.map((chantier) => ({
    id: chantier.id,
    name: chantier.name,
    isDismissed: chantier.isDismissed,
    percent: completedPercent(chantier),
    cancelledPercent: cancelledPercent(chantier),
  })),
);
</script>

<TeamViewPanel tab="constellation">
  {#if tickets.data}
    <TeamConstellation
      {people}
      tickets={tickets.data}
      chantiers={drawn}
      sprint={sprint?.name}
      {hasTeam}
      class="-mx-4 -mb-4"
    />
  {:else if tickets.isError}
    <ErrorState title="Could not load the constellation" />
  {:else}
    <LoadingState label="Loading the constellation…" />
  {/if}
</TeamViewPanel>
