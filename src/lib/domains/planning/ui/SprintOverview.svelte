<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Snippet } from "svelte";
import { dateToTodaiDate, formatWeek } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import IconArrowDownTray from "#shared/ui/icons/IconArrowDownTray.svelte";
import { resolve } from "$app/paths";
import { notionDatabaseQueryOptions } from "../api/queries";
import { isUnused, sprintsByState } from "../model/sprints";
import type { Sprint } from "../model/types";
import PlanningOverview from "./PlanningOverview.svelte";
import PlanningProgress from "./PlanningProgress.svelte";
import SprintsNotionLine from "./SprintsNotionLine.svelte";
import SprintUpsertModal from "./SprintUpsertModal.svelte";

type SprintOverviewProps = {
  sprints: readonly Sprint[];
  /** Whether the workspace is connected to Notion. */
  isConnected: boolean;
  /** To get the sprints from Notion, or to change their database. */
  onSetup: () => void;
  /** Above them, e.g. what's left of the last one. */
  children?: Snippet;
};
const { sprints, isConnected, onSetup, children }: SprintOverviewProps =
  $props();

const notion = createQuery(() => notionDatabaseQueryOptions);
const setup = $derived(notion.data?.sprints);

const byState = $derived(sprintsByState(sprints, dateToTodaiDate(new Date())));
const sections = $derived([
  { title: "Current", items: byState.current },
  { title: "Upcoming", items: byState.upcoming },
  {
    title: "Ended",
    items: byState.ended.filter((sprint) => !isUnused(sprint)),
  },
]);

let creating = $state(false);
</script>

<PlanningOverview
  title="Sprints"
  subtitle="Periods to plan tickets in, whether or not they have a day."
  createLabel="New sprint"
  onCreate={() => (creating = true)}
  {sections}
  empty="No sprints yet. Create one, then add tickets to it from its page or from their menu."
  hrefOf={({ id }) => resolve("/(workspace)/sprints/[id]", { id })}
>
  {#snippet actions()}
    {#if notion.isSuccess && !setup}
      <Button variant="secondary" onclick={onSetup}>
        <IconArrowDownTray class="self-center" />
        Get sprints from Notion
      </Button>
    {/if}
  {/snippet}
  {#snippet item(sprint)}
    <span class="text">
      <span class="name">{sprint.name}</span>
      {#if sprint.notion && !sprint.notion.isAvailable}
        <span class="goal text-amber-300!">
          Its page isn't available in Notion anymore
        </span>
      {:else if sprint.goal}
        <span class="goal">{sprint.goal}</span>
      {/if}
    </span>
    <span class="days">
      {formatWeek({ start: sprint.startDay, end: sprint.endDay })}
    </span>
    <span class="progress"><PlanningProgress progress={sprint} /></span>
  {/snippet}
  {#if setup}
    <SprintsNotionLine {setup} {isConnected} {onSetup} />
  {/if}
  {@render children?.()}
</PlanningOverview>
{#if creating}
  <SprintUpsertModal bind:show={creating} />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .text {
    @apply flex min-w-0 flex-1 flex-col;
  }

  .name {
    @apply truncate text-sm/6 font-medium text-white;
  }

  .goal {
    @apply truncate text-xs/5 text-slate-400;
  }

  .days {
    @apply shrink-0 text-sm text-slate-300 tabular-nums;
  }

  /* As those of the chantiers */
  .progress {
    @apply w-72 shrink-0 [--progress-width:--spacing(24)];
    @apply @3xl:w-84 @4xl:w-96 @4xl:[--progress-width:--spacing(32)];
  }
</style>
