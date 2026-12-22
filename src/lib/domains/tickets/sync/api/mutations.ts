import type { UUID } from "node:crypto";
import { createMutation, useQueryClient } from "@tanstack/svelte-query";
import type { Chantier } from "#domains/planning";
import type { MutationHooks } from "#shared/ipc/mutations.ts";
import { workspaceDataKey } from "#shared/ipc/queryClient.ts";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { invalidateTickets, ticketKeys } from "../../api/queries";
import { countTickets } from "../model/messages";
import type {
  Departures,
  NotionTickets,
  StatusArrangement,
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
 * Syncs the tickets of the chantier `getChantier()` from now on, as last read for the window, with these regular tickets.
 * Must be called during component initialization.
 */
export const createStartTicketSyncMutation = (
  getChantier: () => Pick<Chantier, "id">,
  hooks: MutationHooks<readonly string[], null> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (ticketIds: readonly string[]) =>
      invokeTicketSync({
        name: "start_ticket_sync",
        args: { chantierId: getChantier().id, ticketIds },
      }),
    onSuccess: async (_, ticketIds) => {
      // Closed once the tickets are there
      await queryClient.invalidateQueries({ queryKey: workspaceDataKey });
      hooks.onSuccess?.(null, ticketIds);
    },
  }));
};

/** Doesn't sync the tickets of a chantier anymore. Must be called during component initialization. */
export const createStopTicketSyncMutation = (
  hooks: MutationHooks<UUID, Departures> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (chantierId: UUID) =>
      invokeTicketSync({ name: "stop_ticket_sync", args: { chantierId } }),
    onSuccess: (departures, chantierId) => {
      hooks.onSuccess?.(departures, chantierId);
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

/** Asks Notion for all the tickets of a synced chantier now. Must be called during component initialization. */
export const createRefreshTicketsMutation = (getChantierId: () => UUID) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => refreshTickets(queryClient, getChantierId(), true),
    // As if it was asked on its own
    onSuccess: (refresh) =>
      queryClient.setQueryData(ticketsRefreshKey(getChantierId()), refresh),
  }));
};

/**
 * Brings back the synced tickets of a chantier that the user deleted, then gives them their last values from Notion. Must
 * be called during component initialization.
 */
export const createRestoreSyncedTicketsMutation = (
  getChantierId: () => UUID,
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () =>
      invokeTicketSync({
        name: "restore_synced_tickets",
        args: { chantierId: getChantierId() },
      }),
    onSuccess: async (count) => {
      toasts.show(`Restored ${countTickets(count)}`);
      await invalidateTickets(queryClient);
      // Without waiting for Notion
      void queryClient.invalidateQueries({
        queryKey: ticketsRefreshKey(getChantierId()),
      });
    },
    onError: () =>
      toasts.show("Could not restore the tickets", { tone: "error" }),
  }));
};
