import type { UUID } from "node:crypto";
import { type QueryClient, queryOptions } from "@tanstack/svelte-query";
import { Channel } from "@tauri-apps/api/core";
import { refreshIntegrationsAttention } from "#domains/workspaces";
import { queryClient, workspaceDataKey } from "#shared/ipc/queryClient.ts";
import { invalidateTickets, ticketKeys } from "../../api/queries";
import type { NotionTickets, SprintTeams, SyncScope } from "../model/types";
import { ticketDepartures } from "../state/departures.svelte";
import { invokeTicketSync } from "./commands";

export const ticketSyncQueryOptions = (scope: SyncScope) =>
  queryOptions({
    queryKey: ticketKeys.sync(scope),
    queryFn: () =>
      invokeTicketSync({ name: "get_ticket_sync", args: { scope } }),
  });

/** The statuses that the tickets can have, refreshed with them. */
export const ticketStatusesQueryOptions = queryOptions({
  queryKey: ticketKeys.statuses(),
  queryFn: () => invokeTicketSync({ name: "get_ticket_statuses" }),
});

/** Apart from the tickets, for a change of theirs not to ask Notion again. */
export const ticketsRefreshKey = (scope: SyncScope) =>
  [...workspaceDataKey, "ticketsRefresh", scope] as const;

/** How often Notion is asked for changes while a synced chantier or sprint is shown. */
const TICKETS_INTERVAL = 5 * 60 * 1000;

/** Asks Notion for the changes of the tickets of `scope`, then lists them again if it answered. */
export const refreshTickets = async (
  client: QueryClient,
  scope: SyncScope,
  force: boolean,
) => {
  const refresh = await invokeTicketSync({
    name: "refresh_synced_tickets",
    args: { scope, force },
  });
  ticketDepartures.add(scope.id, refresh.left);
  refreshIntegrationsAttention(client);
  // As if it was asked on its own, and first: the statuses of the links are asked once the tickets are listed again,
  // after the last refresh of these tickets
  if (force) client.setQueryData(ticketsRefreshKey(scope), refresh);
  if (refresh.isRead) await invalidateTickets(client);
  return refresh;
};

/**
 * Keeps the synced tickets of `scope` up to date with Notion: each time it's shown, every 5 minutes, and on window
 * focus. Notion is only asked if it's long enough ago.
 */
export const ticketsRefreshQueryOptions = (scope: SyncScope) =>
  queryOptions({
    queryKey: ticketsRefreshKey(scope),
    queryFn: () => refreshTickets(queryClient, scope, false),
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

/** The teams of the tickets of the sprint `id`, by the column `column` or else by the best one. */
export const sprintTeamsQueryOptions = (
  id: UUID,
  setup: NotionTickets,
  column: string | null,
  onRead: (count: number) => void,
) =>
  queryOptions({
    queryKey: [...notionKey, "teams", id, setup, column] as const,
    queryFn: () => {
      onRead(0);
      return invokeTicketSync({
        name: "read_sprint_teams",
        args: { id, setup, column, onRead: new Channel(onRead) },
      });
    },
    ...askedToNotion,
  });

/** All the tickets of `scope` in Notion, as they would be synced with `setup`, and with these `teams` for a sprint. */
export const readyTicketsQueryOptions = (
  scope: SyncScope,
  setup: NotionTickets,
  teams: SprintTeams | null,
  onRead: (count: number) => void,
) =>
  queryOptions({
    queryKey: [...notionKey, "ready", scope, setup, teams] as const,
    queryFn: () => {
      onRead(0);
      return invokeTicketSync({
        name: "read_tickets_to_sync",
        args: { scope, setup, teams, onRead: new Channel(onRead) },
      });
    },
    ...askedToNotion,
  });

/** What a stop would do now. */
export const ticketSyncStopQueryOptions = (scope: SyncScope) =>
  queryOptions({
    queryKey: [...ticketKeys.sync(scope), "stop"] as const,
    queryFn: () =>
      invokeTicketSync({
        name: "count_ticket_sync_stop",
        args: { scope },
      }),
    staleTime: 0,
  });
