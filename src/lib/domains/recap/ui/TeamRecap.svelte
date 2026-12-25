<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { dateToTodaiDate } from "#core/time";
import {
  chantiersQueryOptions,
  notionDatabaseQueryOptions,
  sprintsQueryOptions,
} from "#domains/planning";
import { teamQueryOptions } from "#domains/team";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import {
  recapPeopleQueryOptions,
  recapTicketsQueryOptions,
} from "../api/queries";
import { findGap } from "../model/gaps";
import { createRecap } from "../model/recap";
import { sprintToOpen } from "../model/sprint";
import { recapView } from "../state/recapView.svelte";
import RecapGapState from "./RecapGapState.svelte";
import SprintRecap from "./SprintRecap.svelte";

/** Team Recap: who works on what, one sprint at a time. It only shows the tickets. */

const team = createQuery(() => teamQueryOptions);
const people = createQuery(() => ({
  ...recapPeopleQueryOptions(team.data?.login ?? null),
  enabled: team.data !== undefined,
}));
const sprints = createQuery(() => sprintsQueryOptions);
const sprint = $derived(
  sprints.data?.find(({ id }) => id === recapView.sprintId) ??
    sprintToOpen(sprints.data ?? [], dateToTodaiDate(new Date())),
);
const tickets = createQuery(() => ({
  ...recapTicketsQueryOptions(sprint?.id ?? null),
  enabled: sprints.data !== undefined,
}));
const chantiers = createQuery(() => chantiersQueryOptions);
const notion = createQuery(() => notionDatabaseQueryOptions);

/** All at once: each query only tells the changes of what was read of it. */
const loaded = $derived.by(() => {
  const all = {
    team: team.data,
    people: people.data,
    sprints: sprints.data,
    tickets: tickets.data,
    chantiers: chantiers.data,
    notion: notion.data,
  };
  return all.team !== undefined &&
    all.people &&
    all.sprints &&
    all.tickets &&
    all.chantiers &&
    all.notion !== undefined
    ? {
        recap: createRecap(
          all.tickets.tickets,
          all.people.people,
          all.team !== null,
        ),
        sprints: all.sprints,
        hasSynced: all.tickets.hasSynced,
        chantiers: all.chantiers,
        database: all.notion?.tickets ?? null,
      }
    : undefined;
});
const isError = $derived(
  [team, people, sprints, tickets, chantiers, notion]
    .map(({ isError }) => isError)
    .some(Boolean),
);
const hasPeople = $derived(loaded?.recap.columns.some(({ person }) => person));
</script>

<div class="recap">
  {#if !loaded}
    <LoadingState state={isError ? "error" : "loading"}>
      {#snippet loading()}
        Loading the recap...
      {/snippet}
      {#snippet error()}
        Could not load the recap.
      {/snippet}
    </LoadingState>
  {:else if sprint && hasPeople}
    <SprintRecap
      {...loaded}
      {sprint}
      onPick={(id) => (recapView.sprintId = id)}
    />
  {:else}
    {@const gap = findGap({
      sprint,
      recap: loaded.recap,
      hasSynced: loaded.hasSynced,
      isConnected: true,
      hasPeopleColumn: true,
    })}
    {#if gap}
      <RecapGapState {gap} {sprint} database="" onSync={() => {}} />
    {/if}
  {/if}
</div>

<style lang="postcss">
  @reference "tailwindcss";

  /* Takes the width left by the side panel */
  .recap {
    @apply flex h-full min-w-0 flex-1 flex-col gap-4 pt-6;
  }
</style>
