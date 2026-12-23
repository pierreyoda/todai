import type { UUID } from "node:crypto";
import { keepPreviousData, queryOptions } from "@tanstack/svelte-query";
import { ticketsKey } from "#shared/ipc/queryClient.ts";
import { invokeRecap } from "./commands";

/** With the tickets, as they tell who's there: a check of them can also give someone a new name. */
export const recapKeys = {
  all: [...ticketsKey, "recap"] as const,
  /** Those that the user picked. */
  allPeople: () => [...recapKeys.all, "people"] as const,
  people: (login: string | null) => [...recapKeys.allPeople(), login] as const,
  ticketPeople: (sprintId: UUID | null) =>
    [...recapKeys.all, "ticketPeople", sprintId] as const,
  tickets: (sprintId: UUID | null) =>
    [...recapKeys.all, "tickets", sprintId] as const,
};

/** The people that the user picked. `login` is who the user is in their team, if there's one: who's who depends on it. */
export const recapPeopleQueryOptions = (login: string | null) =>
  queryOptions({
    queryKey: recapKeys.people(login),
    queryFn: () => invokeRecap({ name: "get_recap_people" }),
  });

/** Those that can be picked, with their number of tickets in the sprint `sprintId`. */
export const ticketPeopleQueryOptions = (sprintId: UUID | null) =>
  queryOptions({
    queryKey: recapKeys.ticketPeople(sprintId),
    queryFn: () =>
      invokeRecap({ name: "list_ticket_people", args: { sprintId } }),
    // While the sprints load
    placeholderData: keepPreviousData,
  });

/** The tickets of the sprint `sprintId`, with who has them. */
export const recapTicketsQueryOptions = (sprintId: UUID | null) =>
  queryOptions({
    queryKey: recapKeys.tickets(sprintId),
    queryFn: () =>
      invokeRecap({ name: "list_recap_tickets", args: { sprintId } }),
    // While another sprint loads
    placeholderData: keepPreviousData,
  });
