import { createQuery } from "@tanstack/svelte-query";
import {
  sortTickets,
  TICKET_SORTS,
  type TicketSort,
  withoutHidden,
} from "../model/sorting";
import type { Ticket, TicketScope } from "../model/types";
import { ticketStatusesQueryOptions } from "../sync/api/queries";

/** The views that can be sorted otherwise than in the order of the workspace, by where their sort is kept. */
const STORAGE_KEYS = {
  chantier: "todai:chantier-ticket-sort",
  sprint: "todai:sprint-ticket-sort",
} as const;
type SortedKind = keyof typeof STORAGE_KEYS;

const sortedKindOf = ({ kind }: TicketScope): SortedKind | undefined =>
  kind === "chantier" || kind === "sprint" ? kind : undefined;

const readSort = (kind: SortedKind): TicketSort => {
  try {
    const stored = localStorage.getItem(STORAGE_KEYS[kind]);
    return TICKET_SORTS.find((sort) => sort === stored) ?? "manual";
  } catch {
    return "manual";
  }
};

/** One for all the chantiers, one for all the sprints, as a list or as a board: kept on this machine. */
const picked = $state({
  chantier: readSort("chantier"),
  sprint: readSort("sprint"),
});

/** How the tickets of `scope` are sorted. */
export const sortOf = (scope: TicketScope): TicketSort => {
  const kind = sortedKindOf(scope);
  return kind ? picked[kind] : "manual";
};

const pickSort = (scope: TicketScope, sort: TicketSort) => {
  const kind = sortedKindOf(scope);
  if (!kind) return;
  picked[kind] = sort;
  try {
    localStorage.setItem(STORAGE_KEYS[kind], sort);
  } catch {
    // Only until todai is restarted, then
  }
};

/** Sorts the tickets of a view, in a list or a board. Must be called during component initialization. */
export const createTicketSorting = (getScope: () => TicketScope) => {
  const isAvailable = $derived(!!sortedKindOf(getScope()));
  const query = createQuery(() => ({
    ...ticketStatusesQueryOptions,
    enabled: isAvailable,
  }));
  const statuses = $derived(query.data?.statuses ?? []);
  const current = $derived(sortOf(getScope()));
  let configuring = $state(false);
  return {
    get isAvailable() {
      return isAvailable;
    },
    get current() {
      return current;
    },
    /** Sorts all the chantiers, or all the sprints, this way. */
    pick: (sort: TicketSort) => pickSort(getScope(), sort),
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
