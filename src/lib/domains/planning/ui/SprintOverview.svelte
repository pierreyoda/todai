<script lang="ts">
import type { Snippet } from "svelte";
import { dateToTodaiDate, formatWeek } from "#core/time";
import { resolve } from "$app/paths";
import { sprintsByState } from "../model/sprints";
import type { Sprint } from "../model/types";
import PlanningOverview from "./PlanningOverview.svelte";
import PlanningProgress from "./PlanningProgress.svelte";
import SprintUpsertModal from "./SprintUpsertModal.svelte";

type SprintOverviewProps = {
  sprints: readonly Sprint[];
  /** Above them, e.g. what's left of the last one. */
  children?: Snippet;
};
const { sprints, children }: SprintOverviewProps = $props();

const byState = $derived(sprintsByState(sprints, dateToTodaiDate(new Date())));
const sections = $derived([
  { title: "Current", items: byState.current },
  { title: "Upcoming", items: byState.upcoming },
  { title: "Ended", items: byState.ended },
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
  {children}
>
  {#snippet item(sprint)}
    <span class="text">
      <span class="name">{sprint.name}</span>
      {#if sprint.goal}
        <span class="goal">{sprint.goal}</span>
      {/if}
    </span>
    <span class="days">
      {formatWeek({ start: sprint.startDay, end: sprint.endDay })}
    </span>
    <span class="progress"><PlanningProgress progress={sprint} /></span>
  {/snippet}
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

  /* As wide for all, so that the bars line up */
  .progress {
    @apply w-72 shrink-0;
  }
</style>
