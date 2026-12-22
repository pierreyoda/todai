import { queryOptions } from "@tanstack/svelte-query";
import { workspaceDataKey } from "#shared/ipc/queryClient.ts";
import { invokeTeam } from "./commands";

export const teamKeys = {
  all: [...workspaceDataKey, "team"] as const,
  link: () => [...teamKeys.all, "link"] as const,
  members: () => [...teamKeys.all, "members"] as const,
  scope: () => [...teamKeys.all, "scope"] as const,
};

/** The team of the active workspace: `null` if it's local. */
export const teamQueryOptions = queryOptions({
  queryKey: teamKeys.link(),
  queryFn: () => invokeTeam({ name: "get_team" }),
});

/** The members of the team of the active workspace: none if it's local. */
export const teamMembersQueryOptions = queryOptions({
  queryKey: teamKeys.members(),
  queryFn: () => invokeTeam({ name: "list_team_members" }),
});

/** Counted each time it's shown: no change of the tickets refreshes it. */
export const sharedScopeQueryOptions = queryOptions({
  queryKey: teamKeys.scope(),
  queryFn: () => invokeTeam({ name: "get_shared_scope" }),
  staleTime: 0,
});
