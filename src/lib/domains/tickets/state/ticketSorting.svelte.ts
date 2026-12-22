import { createQuery } from "@tanstack/svelte-query";
import {
  sortTickets,
  TICKET_SORTS,
  type TicketSort,
  withoutHidden,
} from "../model/sorting";
import type { Ticket, TicketScope } from "../model/types";
import { ticketStatusesQueryOptions } from "../sync/api/queries";

const STORAGE_KEY = "todai:chantier-ticket-sort";

const readSort = (): TicketSort => {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    return TICKET_SORTS.find((sort) => sort === stored) ?? "manual";
  } catch {
    return "manual";
  }
};

/** The same for all the chantiers, as a list or as a board: kept on this machine. */
let picked = $state(readSort());

/** How the tickets of `scope` are sorted: only those of a chantier can be otherwise than in the order of the workspace. */
export const sortOf = (scope: TicketScope): TicketSort =>
  scope.kind === "chantier" ? picked : "manual";

const pickSort = (sort: TicketSort) => {
  picked = sort;
  try {
    localStorage.setItem(STORAGE_KEY, sort);
  } catch {
    // Only until todai is restarted, then
  }
};

/** Sorts the tickets of a view, in a list or a board. Must be called during component initialization. */
export const createTicketSorting = (getScope: () => TicketScope) => {
  const query = createQuery(() => ({
    ...ticketStatusesQueryOptions,
    enabled: getScope().kind === "chantier",
  }));
  const statuses = $derived(query.data?.statuses ?? []);
  const current = $derived(sortOf(getScope()));
  let configuring = $state(false);
  return {
    get isAvailable() {
      return getScope().kind === "chantier";
    },
    get current() {
      return current;
    },
    /** Sorts all the chantiers this way. */
    pick: pickSort,
    /** Those of the tickets in Notion: none if they don't come from there. */
    get statuses() {
      return statuses;
    },
    /** Whether the window to arrange the statuses is shown. */
    get configuring() {
      return configuring;
    },
    set configuring(shown: boolean) {
      configuring = shown;
    },
    /** `tickets` as sorted, without those whose status is hidden, if sorted by status. */
    apply: (tickets: readonly Ticket[]): readonly Ticket[] =>
      sortTickets(
        current === "status" ? withoutHidden(tickets, statuses) : tickets,
        current,
        statuses,
      ),
  };
};

export type TicketSorting = ReturnType<typeof createTicketSorting>;
