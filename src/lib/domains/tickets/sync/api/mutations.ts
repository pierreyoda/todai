import { createMutation, useQueryClient } from "@tanstack/svelte-query";
import type { MutationHooks } from "#shared/ipc/mutations.ts";
import { workspaceDataKey } from "#shared/ipc/queryClient.ts";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { invalidateTickets, ticketKeys } from "../../api/queries";
import { countTickets } from "../model/messages";
import type {
  NotionTickets,
  PickedTicket,
  StatusArrangement,
  SyncScope,
  SyncStop,
} from "../model/types";
import { invokeTicketSync } from "./commands";
import { refreshTickets, ticketsRefreshKey } from "./queries";

/**
 * Changes the database of the tickets, or its columns. Stays pending until the workspace is up to date, as many tickets
 * can change. Must be called during component initialization.
 */
export const createSetTicketSetupMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (setup: NotionTickets) =>
      invokeTicketSync({ name: "set_ticket_setup", args: { setup } }),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: workspaceDataKey }),
  }));
};

/**
 * Syncs the tickets of `getScope()` from now on, as last read for the window, with these regular tickets.
 * Must be called during component initialization.
 */
export const createStartTicketSyncMutation = (
  getScope: () => SyncScope,
  hooks: MutationHooks<readonly PickedTicket[], null> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (picked: readonly PickedTicket[]) =>
      invokeTicketSync({
        name: "start_ticket_sync",
        args: { scope: getScope(), picked },
      }),
    onSuccess: async (_, picked) => {
      // Closed once the tickets are there
      await queryClient.invalidateQueries({ queryKey: workspaceDataKey });
      hooks.onSuccess?.(null, picked);
    },
  }));
};

/** Doesn't sync the tickets of a chantier or of a sprint anymore. Must be called during component initialization. */
export const createStopTicketSyncMutation = (
  hooks: MutationHooks<SyncScope, SyncStop> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (scope: SyncScope) =>
      invokeTicketSync({ name: "stop_ticket_sync", args: { scope } }),
    onSuccess: (stopped, scope) => {
      hooks.onSuccess?.(stopped, scope);
      return queryClient.invalidateQueries({ queryKey: workspaceDataKey });
    },
  }));
};

/** Arranges the statuses of the tickets, or follows Notion again. Must be called during component initialization. */
export const createArrangeStatusesMutation = (
  hooks: MutationHooks<StatusArrangement | null, null> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (arrangement: StatusArrangement | null) =>
      invokeTicketSync({
        name: "arrange_ticket_statuses",
        args: { arrangement },
      }),
    onSuccess: async (_, arrangement) => {
      await queryClient.invalidateQueries({ queryKey: ticketKeys.statuses() });
      hooks.onSuccess?.(null, arrangement);
    },
  }));
};

/** Asks Notion for all the synced tickets of `getScope()` now. Must be called during component initialization. */
export const createRefreshTicketsMutation = (getScope: () => SyncScope) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => refreshTickets(queryClient, getScope(), true),
    // As if it was asked on its own
    onSuccess: (refresh) =>
      queryClient.setQueryData(ticketsRefreshKey(getScope()), refresh),
  }));
};

/**
 * Brings back the synced tickets of `getScope()` that the user deleted, then gives them their last values from Notion. Must
 * be called during component initialization.
 */
export const createRestoreSyncedTicketsMutation = (
  getScope: () => SyncScope,
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () =>
      invokeTicketSync({
        name: "restore_synced_tickets",
        args: { scope: getScope() },
      }),
    onSuccess: async (count) => {
      toasts.show(`Restored ${countTickets(count)}`);
      await invalidateTickets(queryClient);
      // Without waiting for Notion
      void queryClient.invalidateQueries({
        queryKey: ticketsRefreshKey(getScope()),
      });
    },
    onError: () =>
      toasts.show("Could not restore the tickets", { tone: "error" }),
  }));
};
