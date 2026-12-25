<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { dateToTodaiDate } from "#core/time";
import { teamPeopleQueryOptions } from "#domains/people";
import {
  chantiersQueryOptions,
  notionDatabaseQueryOptions,
  sprintsQueryOptions,
} from "#domains/planning";
import { teamQueryOptions } from "#domains/team";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Page from "#shared/ui/wrappers/Page.svelte";
import { recapTicketsQueryOptions } from "../api/queries";
import { findGap } from "../model/gaps";
import { createRecap } from "../model/recap";
import { sprintToOpen } from "../model/sprint";
import { recapView } from "../state/recapView.svelte";
import RecapGapState from "./RecapGapState.svelte";
import SprintRecap from "./SprintRecap.svelte";

/** Team Recap: who works on what, one sprint at a time. It only shows the tickets. */

const team = createQuery(() => teamQueryOptions);
const people = createQuery(() => ({
  ...teamPeopleQueryOptions(team.data?.login ?? null),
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

<!-- The columns scroll, not the page -->
<Page scroll={false}>
  {#if !loaded}
    {#if isError}
      <ErrorState title="Could not load the recap" />
    {:else}
      <LoadingState label="Loading the recap…" />
    {/if}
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
</Page>
