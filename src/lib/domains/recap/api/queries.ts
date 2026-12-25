import type { UUID } from "node:crypto";
import { keepPreviousData, queryOptions } from "@tanstack/svelte-query";
import { ticketsKey } from "#shared/ipc/queryClient.ts";
import { invokeRecap } from "./commands";

export const recapKeys = {
  all: [...ticketsKey, "recap"] as const,
  tickets: (sprintId: UUID | null) =>
    [...recapKeys.all, "tickets", sprintId] as const,
};

/** The tickets of the sprint `sprintId`, with who has them. */
export const recapTicketsQueryOptions = (sprintId: UUID | null) =>
  queryOptions({
    queryKey: recapKeys.tickets(sprintId),
    queryFn: () =>
      invokeRecap({ name: "list_recap_tickets", args: { sprintId } }),
    // While another sprint loads
    placeholderData: keepPreviousData,
  });
