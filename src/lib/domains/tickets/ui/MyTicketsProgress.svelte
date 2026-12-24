<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { PlanningProgress, type Sprint } from "#domains/planning";
import { ticketsQueryOptions } from "../api/queries";
import { progressOf } from "../model/people";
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
</script>

{#if people.isMineOnly && !people.isPending && !people.error}
  <span class="mine">
    <span class="label">Mine</span>
    <PlanningProgress
      progress={progressOf(
        (tickets.data ?? []).filter(people.isShown),
        statuses.data?.statuses ?? [],
      )}
      color="var(--color-sky-400)"
    />
  </span>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .mine {
    @apply flex items-center gap-3;
  }

  .label {
    @apply text-xs/5 font-medium text-slate-300;
  }
</style>
