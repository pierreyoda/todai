import { type QueryClient, queryOptions } from "@tanstack/svelte-query";

import type { Day, Month } from "#core/time";
import { addDays, monthBounds, monthOf } from "#core/time";
import { workspaceDataKey } from "#shared/ipc/queryClient.ts";
import { UNFINISHED_TICKETS_LOOKBACK_DAYS } from "../model/constants";
import type { Ticket } from "../model/types";
import { invokeTickets } from "./commands";

/**
 * Days are nested in their month, so that invalidating a month also refreshes the lists of its days.
 * Month keys are `YYYY-MM`, so they never collide with `"months"`.
 */
export const ticketKeys = {
  all: [...workspaceDataKey, "tickets"] as const,
  /** Per-month statistics. */
  months: () => [...ticketKeys.all, "months"] as const,
  month: (month: Month) => [...ticketKeys.all, month] as const,
  day: (day: Day) => [...ticketKeys.month(monthOf(day)), day] as const,
  /** Unfinished tickets of the days before one, which may span several months: refreshed along with any of them. */
  unfinished: () => [...ticketKeys.all, "unfinished"] as const,
  unfinishedBefore: (day: Day) => [...ticketKeys.unfinished(), day] as const,
};

export const ticketsQueryOptions = (day: Day) =>
  queryOptions({
    queryKey: ticketKeys.day(day),
    queryFn: () => invokeTickets({ name: "list_tickets", args: { day } }),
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
 * Refreshes what depends on the tickets of `day`, after changing them: its month (with its days' lists), the per-month
 * statistics, and the unfinished tickets before a day. Awaitable, so that a mutation can stay pending until then.
 */
export const invalidateTicketsOf = (queryClient: QueryClient, day: Day) =>
  Promise.all([
    queryClient.invalidateQueries({ queryKey: ticketKeys.month(monthOf(day)) }),
    queryClient.invalidateQueries({ queryKey: ticketKeys.months() }),
    queryClient.invalidateQueries({ queryKey: ticketKeys.unfinished() }),
  ]);

/** The cached lists that can hold a ticket of `day`: its month, with its days' lists, and the unfinished tickets. */
const listsKeysOf = (day: Day) => [
  ticketKeys.month(monthOf(day)),
  ticketKeys.unfinished(),
];

/**
 * Cancels the refetches in flight of the lists holding `ticket`, so that they don't overwrite a change made to them in
 * the cache.
 */
export const cancelTicketListsOf = (
  queryClient: QueryClient,
  ticket: Pick<Ticket, "day">,
) =>
  Promise.all(
    listsKeysOf(ticket.day).map((queryKey) =>
      queryClient.cancelQueries({ queryKey }),
    ),
  );

/**
 * Sets the description of `ticket` (`undefined` for none) in the cached lists holding it, rather than refetching them:
 * e.g. at each autosave. Lists without it are left as they are.
 */
export const setCachedTicketDescription = (
  queryClient: QueryClient,
  ticket: Pick<Ticket, "id" | "day">,
  description: string | undefined,
) => {
  for (const queryKey of listsKeysOf(ticket.day)) {
    queryClient.setQueriesData<Ticket[]>({ queryKey }, (tickets) =>
      tickets?.some(({ id }) => id === ticket.id)
        ? tickets.map((cached) =>
            cached.id === ticket.id ? { ...cached, description } : cached,
          )
        : tickets,
    );
  }
};
