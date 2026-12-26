import { partialMatchKey, queryOptions } from "@tanstack/svelte-query";

import { noteKeys } from "#domains/notes";
import { ticketKeys } from "#domains/tickets";
import { queryClient, workspaceDataKey } from "#shared/ipc/queryClient.ts";
import { toCalendarMatches, toWorkspaceMatches } from "../model/search";
import { invokeAgenda } from "./commands";

export const agendaKeys = {
  all: [...workspaceDataKey, "agenda"] as const,
  /** All the searches, to refresh them at once. */
  searches: () => [...agendaKeys.all, "search"] as const,
  search: (query: string) => [...agendaKeys.searches(), query] as const,
  workspaceSearch: (query: string) =>
    [...agendaKeys.searches(), "workspace", query] as const,
};

/** The tickets and the notes matching `query`, as the calendar shows them. */
export const calendarSearchQueryOptions = (query: string) =>
  queryOptions({
    queryKey: agendaKeys.search(query),
    queryFn: () => invokeAgenda({ name: "search_calendar", args: { query } }),
    select: toCalendarMatches,
  });

/** The best matches of `query` among the tickets and the notes, to go to one of them. */
export const workspaceSearchQueryOptions = (query: string) =>
  queryOptions({
    queryKey: agendaKeys.workspaceSearch(query),
    queryFn: () => invokeAgenda({ name: "search_palette", args: { query } }),
    select: toWorkspaceMatches,
  });

// The searches follow the tickets and the notes: refreshed whenever any of their queries is, e.g. once a ticket is
// renamed or deleted from the calendar, rather than each of their mutations also refreshing them.
const searchedKeys = [ticketKeys.all, noteKeys.all];
let refreshScheduled = false;
queryClient.getQueryCache().subscribe((event) => {
  if (event.type !== "updated" || event.action.type !== "invalidate") return;
  if (!searchedKeys.some((key) => partialMatchKey(event.query.queryKey, key)))
    return;
  // Once for all the queries refreshed together
  if (refreshScheduled) return;
  refreshScheduled = true;
  queueMicrotask(() => {
    refreshScheduled = false;
    void queryClient.invalidateQueries({ queryKey: agendaKeys.searches() });
  });
});
