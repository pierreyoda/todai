import { type QueryClient, queryOptions } from "@tanstack/svelte-query";

import type { Day, Month } from "#core/time";
import { addDays, monthBounds } from "#core/time";
import { type Chantier, planningKeys, type Sprint } from "#domains/planning";
import { ticketsKey } from "#shared/ipc/queryClient.ts";
import { UNFINISHED_TICKETS_LOOKBACK_DAYS } from "../model/constants";
import type { Ticket, TicketScope } from "../model/types";
import type { SyncScope } from "../sync/model/types";
import { invokeTickets } from "./commands";

export const ticketKeys = {
  all: ticketsKey,
  /** Per-month statistics. */
  months: () => [...ticketKeys.all, "months"] as const,
  /** Every list of tickets. */
  lists: () => [...ticketKeys.all, "lists"] as const,
  scope: (scope: TicketScope) =>
    [...ticketKeys.lists(), "scope", scope] as const,
  month: (month: Month) => [...ticketKeys.lists(), "month", month] as const,
  /** Unfinished tickets of the days before one. */
  unfinishedBefore: (day: Day) =>
    [...ticketKeys.lists(), "unfinished", day] as const,
  byIds: (ids: readonly string[]) =>
    [...ticketKeys.lists(), "ids", ids] as const,
  /** Those to offer for a chantier. */
  matching: (chantierId: Chantier["id"]) =>
    [...ticketKeys.lists(), "matching", chantierId] as const,
  /** Those that the user is to move or to complete, as their sprint ended. */
  left: (sprintId: Sprint["id"]) =>
    [...ticketKeys.lists(), "left", sprintId] as const,
  /** The IDs of those of the user in a sprint: not a list of tickets. */
  mine: (sprintId: Sprint["id"]) =>
    [...ticketKeys.all, "mine", sprintId] as const,
  /** Those to offer for the sprint that they're in in Notion. */
  sprintOffers: () => [...ticketKeys.all, "sprintOffers"] as const,
  /** Where the synchronization of the tickets of a chantier or of a sprint with Notion stands. */
  sync: (scope: SyncScope) => [...ticketKeys.all, "sync", scope] as const,
  /** How they're related to the sprints in Notion. */
  sprintColumn: () => [...ticketKeys.all, "sprintColumn"] as const,
  /** Those that the synced tickets can have in Notion. */
  statuses: () => [...ticketKeys.all, "statuses"] as const,
  /** What a bulk edit of the synced tickets changes. */
  bulkEdit: () => [...ticketKeys.all, "bulkEdit"] as const,
};

/** The tickets of `scope`, in the order of the workspace. */
export const ticketsQueryOptions = (scope: TicketScope) =>
  queryOptions({
    queryKey: ticketKeys.scope(scope),
    queryFn: () => invokeTickets({ name: "list_tickets", args: { scope } }),
  });

/** The tickets among `ids`, wherever they're planned: e.g. those found by a search. */
export const ticketsByIdsQueryOptions = (ids: readonly string[]) =>
  queryOptions({
    queryKey: ticketKeys.byIds(ids),
    queryFn: () =>
      invokeTickets({ name: "list_tickets_by_ids", args: { ids } }),
  });

/** The tickets without a chantier that are of this one in Notion, to offer to add them. */
export const matchingTicketsQueryOptions = (chantierId: Chantier["id"]) =>
  queryOptions({
    queryKey: ticketKeys.matching(chantierId),
    queryFn: () =>
      invokeTickets({
        name: "list_matching_tickets",
        args: { chantierId },
      }),
  });

/** The IDs of the tickets of the sprint `sprintId` that are the user's. */
export const myTicketsQueryOptions = (sprintId: Sprint["id"]) =>
  queryOptions({
    queryKey: ticketKeys.mine(sprintId),
    queryFn: () =>
      invokeTickets({ name: "list_my_tickets", args: { sprintId } }),
  });

/** The tickets that the user is to move or to complete, as the sprint `sprintId` ended. */
export const leftTicketsQueryOptions = (sprintId: Sprint["id"]) =>
  queryOptions({
    queryKey: ticketKeys.left(sprintId),
    queryFn: () =>
      invokeTickets({ name: "list_left_tickets", args: { sprintId } }),
  });

/** The tickets that are in another sprint in Notion, by this sprint, to offer to move them there. */
export const sprintOffersQueryOptions = queryOptions({
  queryKey: ticketKeys.sprintOffers(),
  queryFn: () => invokeTickets({ name: "list_sprint_offers" }),
});

/** All the tickets of `month`, by day then in display order. */
export const monthTicketsQueryOptions = (month: Month) =>
  queryOptions({
    queryKey: ticketKeys.month(month),
    queryFn: () => {
      const [start, end] = monthBounds(month);
      return invokeTickets({
        name: "list_tickets_between",
        args: { start, end },
      });
    },
  });

export const ticketMonthsQueryOptions = queryOptions({
  queryKey: ticketKeys.months(),
  queryFn: () => invokeTickets({ name: "list_ticket_months" }),
});

/** The tickets left unfinished in the `UNFINISHED_TICKETS_LOOKBACK_DAYS` days before `day`, by day then in display order. */
export const unfinishedTicketsQueryOptions = (day: Day) =>
  queryOptions({
    queryKey: ticketKeys.unfinishedBefore(day),
    queryFn: async () => {
      const tickets = await invokeTickets({
        name: "list_tickets_between",
        args: {
          start: addDays(day, -UNFINISHED_TICKETS_LOOKBACK_DAYS),
          end: addDays(day, -1),
        },
      });
      return tickets.filter((ticket) => !ticket.completed);
    },
  });

/**
 * Refreshes everything about the tickets, after changing some: their lists, as a ticket can be in several ones (e.g.
 * its day's and its sprint's), the per-month statistics, and the progress of the sprints and chantiers. Only what's shown is refetched right away. Awaitable, so
 * that a mutation can stay pending until then.
 */
export const invalidateTickets = (queryClient: QueryClient) =>
  Promise.all([
    queryClient.invalidateQueries({ queryKey: ticketKeys.all }),
    queryClient.invalidateQueries({ queryKey: planningKeys.all }),
  ]);

/** Cancels the refetches in flight of the lists, so that they don't overwrite a change made to them in the cache. */
export const cancelTicketLists = (queryClient: QueryClient) =>
  queryClient.cancelQueries({ queryKey: ticketKeys.lists() });

/**
 * Sets the description of `ticket` (`undefined` for none) in the cached lists holding it, rather than refetching them:
 * e.g. at each autosave. Lists without it are left as they are.
 */
export const setCachedTicketDescription = (
  queryClient: QueryClient,
  ticket: Pick<Ticket, "id">,
  description: string | undefined,
) => {
  queryClient.setQueriesData<Ticket[]>(
    { queryKey: ticketKeys.lists() },
    (tickets) =>
      tickets?.some(({ id }) => id === ticket.id)
        ? tickets.map((cached) =>
            cached.id === ticket.id ? { ...cached, description } : cached,
          )
        : tickets,
  );
};
