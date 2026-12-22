import { queryOptions } from "@tanstack/svelte-query";
import { workspaceDataKey } from "#shared/ipc/queryClient.ts";
import { invokePlanning } from "./commands";

/** They tell the progress of their tickets: also refreshed when tickets change (see `invalidateTickets`). */
export const planningKeys = {
  all: [...workspaceDataKey, "planning"] as const,
  sprints: () => [...planningKeys.all, "sprints"] as const,
  chantiers: () => [...planningKeys.all, "chantiers"] as const,
};

/** The sprints, the soonest first. */
export const sprintsQueryOptions = queryOptions({
  queryKey: planningKeys.sprints(),
  queryFn: () => invokePlanning({ name: "list_sprints" }),
});

/** The chantiers, by name. */
export const chantiersQueryOptions = queryOptions({
  queryKey: planningKeys.chantiers(),
  queryFn: () => invokePlanning({ name: "list_chantiers" }),
});
