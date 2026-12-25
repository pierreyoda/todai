import { createQuery } from "@tanstack/svelte-query";
import { createPeopleFilter } from "#domains/people";
import { type LitShares, litShares, typicalWeight } from "#domains/planning";
import { createWeighing } from "../model/people";
import type { Ticket } from "../model/types";
import { ticketStatusesQueryOptions } from "../sync/api/queries";
import { heldOf } from "../sync/model/synced";

/** Whose tickets are shown among the `getTickets()` of a sprint or of a chantier. Must be called during initialization. */
export const createTicketPeople = (getTickets: () => readonly Ticket[]) => {
  const statuses = createQuery(() => ticketStatusesQueryOptions);
  const weighing = $derived(createWeighing(statuses.data?.statuses ?? []));
  const held = $derived.by(() => {
    const tickets = getTickets();
    const { stateOf, weightOf } = weighing;
    const typical = typicalWeight(
      tickets.map((ticket) => ({ weight: weightOf(ticket) })),
    );
    return tickets.map((ticket) => ({
      ...heldOf(ticket),
      count: 1,
      weight: weightOf(ticket) ?? typical,
      state: stateOf(ticket),
    }));
  });
  const filter = createPeopleFilter(() => held);
  const isShown = (ticket: Ticket): boolean => filter.isShown(heldOf(ticket));
  const lit = $derived<LitShares | undefined>(
    filter.isActive ? litShares(getTickets(), isShown, weighing) : undefined,
  );
  return {
    filter,
    isShown,
    /** What those of the pressed people take of the progress of all the tickets: `undefined` without any. */
    get lit() {
      return lit;
    },
  };
};

export type TicketPeople = ReturnType<typeof createTicketPeople>;
