<script lang="ts">
import { createQuery, keepPreviousData } from "@tanstack/svelte-query";
import { untrack } from "svelte";
import {
  drawnOf,
  peopleTicketsQueryOptions,
  TeamConstellation,
  type TeamPerson,
} from "#domains/people";
import { type Chantier, progressRing, type Sprint } from "#domains/planning";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import { recapView } from "../state/recapView.svelte";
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
let pinned = $state<string>();
$effect(() => {
  const asked = recapView.personToShow;
  if (!asked || !tickets.data) return;
  const isDrawn = drawnOf(people).some(({ id }) => id === asked);
  untrack(() => {
    // The recap has everyone
    if (!isDrawn) {
      recapView.tab = "recap";
      return;
    }
    recapView.personToShow = undefined;
    pinned = asked;
  });
});

const drawn = $derived(
  chantiers.map((chantier) => ({
    id: chantier.id,
    name: chantier.name,
    isDismissed: chantier.isDismissed,
    progress: progressRing(chantier),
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
      bind:pinned
      class="-mx-4 -mb-4"
    />
  {:else if tickets.isError}
    <ErrorState title="Could not load the constellation" />
  {:else}
    <LoadingState label="Loading the constellation…" />
  {/if}
</TeamViewPanel>
