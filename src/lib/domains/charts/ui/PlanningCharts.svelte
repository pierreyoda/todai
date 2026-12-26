<script lang="ts">
import type { UUID } from "node:crypto";
import { createQuery } from "@tanstack/svelte-query";
import { chantiersQueryOptions, sprintsQueryOptions } from "#domains/planning";
import { type SyncScope, TicketWindow } from "#domains/tickets";
import EmptyState from "#shared/ui/organisms/EmptyState.svelte";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Grid from "#shared/ui/wrappers/Grid.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import { planningChartQueryOptions } from "../api/queries";
import { createScope } from "../model/scope";
import ChantierPartsCard from "./ChantierPartsCard.svelte";
import ChantierProgressCard from "./ChantierProgressCard.svelte";
import SprintProgressCard from "./SprintProgressCard.svelte";
import StatusDaysCard from "./StatusDaysCard.svelte";
import StatusTimesCard from "./StatusTimesCard.svelte";

/** The charts of a sprint or of a chantier: of all its tickets, whatever the filters of its page. */
type PlanningChartsProps = { scope: SyncScope };
const { scope: of }: PlanningChartsProps = $props();

const data = createQuery(() => planningChartQueryOptions(of));
const sprints = createQuery(() => sprintsQueryOptions);
const chantiers = createQuery(() => chantiersQueryOptions);

const sprint = $derived(
  of.kind === "sprint"
    ? sprints.data?.find(({ id }) => id === of.id)
    : undefined,
);
const chantier = $derived(
  of.kind === "chantier"
    ? chantiers.data?.find(({ id }) => id === of.id)
    : undefined,
);
const color = $derived(chantier?.color ?? "var(--color-accent)");
const now = $derived(new Date(data.dataUpdatedAt));
const scope = $derived(data.data && createScope(data.data, now));
const isEmpty = $derived(!scope?.tickets.some(({ isHere }) => isHere));

let openedId = $state<UUID>();
</script>

{#if data.data && scope}
  {@const chart = data.data}
  {#if isEmpty}
    <EmptyState
      title="Nothing to show in charts yet"
      hint={`They need tickets in this ${of.kind}, besides the cancelled ones.`}
    />
  {:else}
    <ScrollArea class="mx-2 flex-1" padding="lg" label="Charts">
      <Grid minColumn="lg" columns={2} gap="lg">
        {#if sprint}
          <SprintProgressCard {chart} {scope} {sprint} {color} class="col-span-full" />
        {:else if chantier}
          <ChantierProgressCard {chart} {scope} {chantier} {color} class="col-span-full" />
        {/if}
        <StatusDaysCard {chart} {now} onOpen={(id) => (openedId = id)} />
        <StatusTimesCard {chart} {color} />
        {#if of.kind === "sprint"}
          <ChantierPartsCard {scope} chantiers={chantiers.data ?? []} class="col-span-full" />
        {/if}
      </Grid>
    </ScrollArea>
  {/if}
{:else if data.isError}
  <ErrorState
    title="Could not load the charts"
    onRetry={() => data.refetch()}
    retryLabel="Try again"
    pending={data.isFetching}
  />
{:else}
  <LoadingState label="Loading the charts…" />
{/if}

{#if openedId}
  <TicketWindow id={openedId} onClose={() => (openedId = undefined)} />
{/if}
