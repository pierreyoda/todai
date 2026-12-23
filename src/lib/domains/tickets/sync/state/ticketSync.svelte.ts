import { createQuery } from "@tanstack/svelte-query";
import { needsUser } from "#core/integrations";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import { describeProblem } from "../../links/model/statuses";
import { createRefreshTicketsMutation } from "../api/mutations";
import {
  ticketSyncQueryOptions,
  ticketsRefreshQueryOptions,
} from "../api/queries";
import type { SyncedGroup, SyncScope } from "../model/types";

/**
 * Keeps the tickets of a chantier or of a sprint up to date with Notion while it's shown, if they're synced, and tells
 * where this stands. Must be called during component initialization.
 */
export const createTicketSync = (
  getScope: () => SyncScope,
  getGroup: () => SyncedGroup,
) => {
  const group = $derived(getGroup());
  const workspace = createQuery(() => activeWorkspaceQueryOptions);
  const isNotionConnected = $derived(isConnected(workspace.data, "notion"));
  const sync = createQuery(() => ({
    ...ticketSyncQueryOptions(getScope()),
    enabled: !!group.notion,
  }));
  const isOn = $derived(!!group.notion && !!sync.data?.isOn);
  const refresh = createQuery(() => ({
    ...ticketsRefreshQueryOptions(getScope()),
    enabled: isOn && isNotionConnected,
  }));
  const refreshNow = createRefreshTicketsMutation(getScope);

  const problem = $derived.by(() => {
    const error = refreshNow.error ?? refresh.error;
    if (error) return { text: String(error), fix: "retry" as const };
    const found = refresh.data?.problem;
    return (
      found && {
        text: describeProblem("notion", found).label,
        fix: needsUser(found) ? ("integrations" as const) : ("retry" as const),
      }
    );
  });

  return {
    get isNotionConnected() {
      return isNotionConnected;
    },
    /** As stored: `undefined` until it's read. */
    get status() {
      return sync.data;
    },
    get isOn() {
      return isOn;
    },
    /** Without a connection, only a teammate can have started it. */
    get canStart() {
      return isNotionConnected && !!group.notion?.isAvailable;
    },
    get isRefreshing() {
      return refresh.isFetching || refreshNow.isPending;
    },
    get checkedAt() {
      return sync.data?.checkedAt;
    },
    /** Why Notion couldn't be asked, and who can fix it. */
    get problem() {
      return problem;
    },
    /** What the user has to set again for the tickets to be read. */
    get obstacle() {
      return refresh.data?.obstacle;
    },
    /** Asks Notion for all of them now. */
    refresh: () => refreshNow.mutate(),
  };
};
