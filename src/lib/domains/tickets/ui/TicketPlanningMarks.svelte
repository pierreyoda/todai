<script lang="ts">
import { dateToTodaiDate, formatRelativeDay } from "#core/time";
import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import type { createTicketPlanning } from "../state/planningGroups.svelte";
import { SPRINT_FROM_NOTION } from "../sync/model/synced";

/** What a ticket is planned on besides its view: its chantier, its sprint and its day. */
type TicketPlanningMarksProps = {
  planning: ReturnType<typeof createTicketPlanning>["current"];
};
const { planning }: TicketPlanningMarksProps = $props();
</script>

{#if planning.chantier}
  <span class="mark" title={`Chantier: ${planning.chantier.name}`}>
    <span class="color" style:background-color={planning.chantier.color}></span>
    <span class="name">{planning.chantier.name}</span>
  </span>
{/if}
{#if planning.sprint}
  <span class="mark" title={planning.isSprintLocked
      ? `Sprint: ${planning.sprint.name}. ${SPRINT_FROM_NOTION}`
      : `Sprint: ${planning.sprint.name}`}>
    <IconFlag />
    <span class="name">{planning.sprint.name}</span>
  </span>
{/if}
{#if planning.day}
  {@const day = formatRelativeDay(planning.day, dateToTodaiDate(new Date()))}
  <span class="mark" title={`Day: ${day}`}>
    <IconCalendar />
    <span class="name day">{day}</span>
  </span>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .mark {
    @apply inline-flex min-w-0 shrink-0 items-center gap-1 text-xs/4 text-slate-300;
    > :global(svg) {
      @apply size-3.5 shrink-0 text-slate-400;
    }
  }

  /* A square, where tags have dots */
  .color {
    @apply size-2 shrink-0 rounded-[2px];
  }

  .name {
    @apply max-w-48 truncate;
    &.day {
      @apply first-letter:uppercase;
    }
  }
</style>
