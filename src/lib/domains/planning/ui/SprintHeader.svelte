<script lang="ts">
import type { Snippet } from "svelte";
import { dateToTodaiDate, formatWeek } from "#core/time";
import Button from "#shared/ui/Button.svelte";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import { sprintState } from "../model/sprints";
import type { Sprint } from "../model/types";
import PlanningHeader from "./PlanningHeader.svelte";
import PlanningProgress from "./PlanningProgress.svelte";
import SprintBadge from "./SprintBadge.svelte";
import SprintUpsertModal from "./SprintUpsertModal.svelte";

type SprintHeaderProps = {
  sprint: Sprint;
  /** After its own buttons, e.g. how to show its tickets. */
  actions?: Snippet;
};
const { sprint, actions: pageActions }: SprintHeaderProps = $props();

let editing = $state(false);
</script>

<PlanningHeader title={sprint.name}>
  {#snippet badge()}
    <SprintBadge state={sprintState(sprint, dateToTodaiDate(new Date()))} />
  {/snippet}
  {#snippet actions()}
    <Button style="outline" size="sm" onclick={() => (editing = true)}>
      Edit
    </Button>
    {@render pageActions?.()}
  {/snippet}
  {#snippet details()}
    <span>{formatWeek({ start: sprint.startDay, end: sprint.endDay })}</span>
    <PlanningProgress progress={sprint} />
  {/snippet}
  {#if sprint.goal}
    <p class="goal">{sprint.goal}</p>
  {/if}
</PlanningHeader>
{#if editing}
  <SprintUpsertModal
    bind:show={editing}
    existing={sprint}
    onDeleted={() => goto(resolve("/(workspace)/sprints"))}
  />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .goal {
    @apply max-h-20 max-w-prose overflow-y-auto text-sm/5 whitespace-pre-line text-slate-400;
  }
</style>
