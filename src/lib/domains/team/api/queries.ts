import { queryOptions } from "@tanstack/svelte-query";
import { queryClient, workspaceDataKey } from "#shared/ipc/queryClient.ts";
import { invokeTeam } from "./commands";

export const teamKeys = {
  all: [...workspaceDataKey, "team"] as const,
  link: () => [...teamKeys.all, "link"] as const,
  members: () => [...teamKeys.all, "members"] as const,
  scope: () => [...teamKeys.all, "scope"] as const,
  sync: () => [...teamKeys.all, "sync"] as const,
  status: () => [...teamKeys.sync(), "status"] as const,
  preview: () => [...teamKeys.sync(), "preview"] as const,
  conflicts: () => [...teamKeys.sync(), "conflicts"] as const,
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

/** Where the synchronization stands: `null` if the workspace is local. Kept up to date by `followLocalChanges`. */
export const syncStatusQueryOptions = queryOptions({
  queryKey: teamKeys.status(),
  queryFn: () => invokeTeam({ name: "get_sync_status" }),
  staleTime: 0,
});

/** What a push would publish. */
export const pushPreviewQueryOptions = queryOptions({
  queryKey: teamKeys.preview(),
  queryFn: () => invokeTeam({ name: "preview_push" }),
  staleTime: 0,
});

export const teamConflictsQueryOptions = queryOptions({
  queryKey: teamKeys.conflicts(),
  queryFn: () => invokeTeam({ name: "list_team_conflicts" }),
  staleTime: 0,
});

/** How long the workspace must stay the same before asking what's left to push, in milliseconds. */
const SETTLED_DELAY = 300;

/**
 * Refreshes the synchronization status each time other data of the workspace changes, until the returned function is
 * called: whatever changes it refreshes (or sets) what's shown of it, without knowing about the team.
 */
export const followLocalChanges = (client = queryClient): (() => void) => {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const unsubscribe = client.getQueryCache().subscribe((event) => {
    if (event.type !== "updated" || event.action.type !== "success") return;
    const isUnder = (prefix: readonly unknown[]) =>
      prefix.every((part, i) => event.query.queryKey[i] === part);
    if (!isUnder(workspaceDataKey) || isUnder(teamKeys.all)) return;
    clearTimeout(timer);
    timer = setTimeout(
      () => void client.invalidateQueries({ queryKey: teamKeys.sync() }),
      SETTLED_DELAY,
    );
  });
  return () => {
    clearTimeout(timer);
    unsubscribe();
  };
};
