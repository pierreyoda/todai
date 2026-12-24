<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import {
  PlanningProgress,
  progressAmong,
  type Sprint,
  typicalWeight,
} from "#domains/planning";
import { ticketsQueryOptions } from "../api/queries";
import { createWeighing } from "../model/people";
import type { TicketScope } from "../model/types";
import { createTicketPeople } from "../state/ticketPeople.svelte";
import { ticketStatusesQueryOptions } from "../sync/api/queries";

/** How far the tickets of the user in a sprint are, while they're the only ones shown. */
type MyTicketsProgressProps = {
  sprint: Sprint;
};
const { sprint }: MyTicketsProgressProps = $props();

const scope = $derived<TicketScope>({ kind: "sprint", id: sprint.id });
const tickets = createQuery(() => ticketsQueryOptions(scope));
const statuses = createQuery(() => ticketStatusesQueryOptions);
const people = createTicketPeople(
  () => scope,
  () => tickets.data ?? [],
);
const progress = $derived.by(() => {
  const { stateOf, weightOf } = createWeighing(statuses.data?.statuses ?? []);
  // Their tickets weigh the same as in the progress of the whole sprint
  const typical = typicalWeight(sprint.weights);
  return progressAmong((tickets.data ?? []).filter(people.isShown), {
    stateOf,
    weightOf: (ticket) => weightOf(ticket) ?? typical,
  });
});
</script>

{#if people.isMineOnly && !people.isPending && !people.error}
  <PlanningProgress
    {progress}
    color="var(--color-sky-400)"
    label="Mine"
    isLarge
  />
{/if}
