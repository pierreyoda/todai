import type { UUID } from "node:crypto";
import { type QueryClient, queryOptions } from "@tanstack/svelte-query";
import { Channel } from "@tauri-apps/api/core";
import { refreshIntegrationsAttention } from "#domains/workspaces";
import { queryClient, workspaceDataKey } from "#shared/ipc/queryClient.ts";
import { invalidateTickets, ticketKeys } from "../../api/queries";
import type { NotionTickets } from "../model/types";
import { ticketDepartures } from "../state/departures.svelte";
import { invokeTicketSync } from "./commands";

export const ticketSyncQueryOptions = (chantierId: UUID) =>
  queryOptions({
    queryKey: ticketKeys.sync(chantierId),
    queryFn: () =>
      invokeTicketSync({ name: "get_ticket_sync", args: { chantierId } }),
  });

/** The statuses that the tickets can have, refreshed with them. */
export const ticketStatusesQueryOptions = queryOptions({
  queryKey: ticketKeys.statuses(),
  queryFn: () => invokeTicketSync({ name: "get_ticket_statuses" }),
});

/** Apart from the tickets, for a change of theirs not to ask Notion again. */
export const ticketsRefreshKey = (chantierId: UUID) =>
  [...workspaceDataKey, "ticketsRefresh", chantierId] as const;

/** How often Notion is asked for changes while a synced chantier is shown. */
const TICKETS_INTERVAL = 5 * 60 * 1000;

/** Asks Notion for the changes of the tickets of a chantier, then lists them again if it answered. */
export const refreshTickets = async (
  client: QueryClient,
  chantierId: UUID,
  force: boolean,
) => {
  const refresh = await invokeTicketSync({
    name: "refresh_chantier_tickets",
    args: { chantierId, force },
  });
  ticketDepartures.add(chantierId, refresh.left);
  refreshIntegrationsAttention(client);
  if (refresh.isRead) await invalidateTickets(client);
  return refresh;
};

/**
 * Keeps the tickets of a synced chantier up to date with Notion: each time it's shown, every 5 minutes, and on window
 * focus. Notion is only asked if it's long enough ago.
 */
export const ticketsRefreshQueryOptions = (chantierId: UUID) =>
  queryOptions({
    queryKey: ticketsRefreshKey(chantierId),
    queryFn: () => refreshTickets(queryClient, chantierId, false),
    staleTime: 0,
    refetchInterval: TICKETS_INTERVAL,
    refetchOnWindowFocus: true,
  });

/**
 * What's asked to Notion for the windows: always again when they're shown, and only then. It's apart from the data of the
 * workspace, for a change of this data not to ask it again.
 */
const askedToNotion = { staleTime: 0, gcTime: 0 } as const;
const notionKey = ["notionTickets"] as const;

/** Those of the database `dataSourceId`, or else of the current or best one. */
export const ticketSetupChoicesQueryOptions = (dataSourceId: string | null) =>
  queryOptions({
    queryKey: [...notionKey, "choices", dataSourceId] as const,
    queryFn: () =>
      invokeTicketSync({
        name: "get_ticket_setup_choices",
        args: { dataSourceId },
      }),
    ...askedToNotion,
  });

/** All the tickets of a chantier in Notion, as they would be synced with `setup`. */
export const readyTicketsQueryOptions = (
  chantierId: UUID,
  setup: NotionTickets,
  onRead: (count: number) => void,
) =>
  queryOptions({
    queryKey: [...notionKey, "ready", chantierId, setup] as const,
    queryFn: () => {
      onRead(0);
      return invokeTicketSync({
        name: "read_chantier_tickets",
        args: { chantierId, setup, onRead: new Channel(onRead) },
      });
    },
    ...askedToNotion,
  });

/** What a stop would do now. */
export const ticketSyncStopQueryOptions = (chantierId: UUID) =>
  queryOptions({
    queryKey: [...ticketKeys.sync(chantierId), "stop"] as const,
    queryFn: () =>
      invokeTicketSync({
        name: "count_ticket_sync_stop",
        args: { chantierId },
      }),
    staleTime: 0,
  });
