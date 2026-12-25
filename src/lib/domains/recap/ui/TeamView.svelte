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
import ConstellationPanel from "./ConstellationPanel.svelte";
import RecapGapState from "./RecapGapState.svelte";
import SprintRecap from "./SprintRecap.svelte";
import TeamViewHeader from "./TeamViewHeader.svelte";
import TeamViewPanel from "./TeamViewPanel.svelte";

/** Team View: who works on what, as a recap of a sprint or as a constellation. It only shows the tickets. */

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
        people: all.people.people,
        hasTeam: all.team !== null,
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
</script>

{#snippet gapState({ recap, hasSynced }: NonNullable<typeof loaded>)}
  {@const gap = findGap({
    sprint,
    recap,
    hasSynced,
    isConnected: true,
    hasPeopleColumn: true,
  })}
  {#if gap}
    <RecapGapState {gap} {sprint} database="" onSync={() => {}} />
  {/if}
{/snippet}

<!-- The columns scroll, not the page -->
<Page scroll={false}>
  {#if !loaded}
    {#if isError}
      <ErrorState title="Could not load the team" />
    {:else}
      <LoadingState label="Loading the team…" />
    {/if}
  {:else if loaded.people.length === 0}
    {@render gapState(loaded)}
  {:else if sprint}
    <SprintRecap
      {...loaded}
      {sprint}
      onPick={(id) => (recapView.sprintId = id)}
    />
  {:else}
    <TeamViewHeader people={loaded.people.length} />
    {#if recapView.tab === "constellation"}
      <ConstellationPanel {...loaded} {sprint} />
    {:else}
      <TeamViewPanel tab="recap">{@render gapState(loaded)}</TeamViewPanel>
    {/if}
  {/if}
</Page>
