import {
  keepPreviousData,
  type QueryClient,
  queryOptions,
} from "@tanstack/svelte-query";
import { Channel } from "@tauri-apps/api/core";
import {
  queryClient,
  ticketsKey,
  workspaceDataKey,
} from "#shared/ipc/queryClient.ts";
import type { NotionSprints, SprintsRefreshReason } from "../model/notionTypes";
import { invokePlanning } from "./commands";

/** They tell the progress of their tickets: also refreshed when tickets change (see `invalidateTickets`). */
export const planningKeys = {
  all: [...workspaceDataKey, "planning"] as const,
  sprints: () => [...planningKeys.all, "sprints"] as const,
  chantiers: () => [...planningKeys.all, "chantiers"] as const,
  notionDatabase: () => [...planningKeys.all, "notionDatabase"] as const,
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

/** The Notion database that the chantiers come from: `null` if there's none. */
export const notionDatabaseQueryOptions = queryOptions({
  queryKey: planningKeys.notionDatabase(),
  queryFn: () => invokePlanning({ name: "get_notion_database" }),
});

/** Apart from the chantiers, for a change of theirs not to ask Notion again. */
export const chantiersRefreshKey = [
  ...workspaceDataKey,
  "chantiersRefresh",
] as const;

/** How often Notion is asked for changes while chantiers, or sprints, are shown. */
const SHOWN_INTERVAL = 10 * 60 * 1000;

/** Asks Notion for the changes of the chantiers, then lists them again if it answered. */
export const refreshChantiers = async (client: QueryClient, force: boolean) => {
  const refresh = await invokePlanning({
    name: "refresh_chantiers",
    args: { force },
  });
  if (refresh.isRead)
    await client.invalidateQueries({ queryKey: planningKeys.all });
  return refresh;
};

/**
 * Keeps the chantiers up to date with Notion: each time they're shown, every 10 minutes, and on window focus. Notion is
 * only asked if it's long enough ago.
 */
export const chantiersRefreshQueryOptions = queryOptions({
  queryKey: chantiersRefreshKey,
  queryFn: () => refreshChantiers(queryClient, false),
  staleTime: 0,
  refetchInterval: SHOWN_INTERVAL,
  refetchOnWindowFocus: true,
});

/** As for the chantiers. */
export const sprintsRefreshKey = [
  ...workspaceDataKey,
  "sprintsRefresh",
] as const;

/** Asks Notion for the sprints and for the tickets in them, then lists both again if it answered. */
export const refreshSprints = async (
  client: QueryClient,
  reason: SprintsRefreshReason,
) => {
  const refresh = await invokePlanning({
    name: "refresh_sprints",
    args: { reason },
  });
  if (refresh.isRead)
    await Promise.all([
      client.invalidateQueries({ queryKey: planningKeys.all }),
      client.invalidateQueries({ queryKey: ticketsKey }),
    ]);
  return refresh;
};

/** Keeps the sprints up to date with Notion while they're shown, as the chantiers. */
export const sprintsRefreshQueryOptions = queryOptions({
  queryKey: sprintsRefreshKey,
  queryFn: () => refreshSprints(queryClient, "shown"),
  staleTime: 0,
  refetchInterval: SHOWN_INTERVAL,
  refetchOnWindowFocus: true,
});

/** Gets the new sprints each day, wherever the user is: tickets are planned in them from other pages too. */
export const sprintsDailyRefreshQueryOptions = queryOptions({
  queryKey: [...workspaceDataKey, "sprintsDailyRefresh"] as const,
  queryFn: () => refreshSprints(queryClient, "daily"),
  staleTime: 0,
  refetchInterval: 60 * 60 * 1000,
});

/**
 * What's asked to Notion for the import window: always again when it's shown, and only then. It's apart from the data of
 * the workspace, for a change of this data not to ask it again.
 */
const askedToNotion = { staleTime: 0, gcTime: 0 } as const;
const notionKey = ["notionImport"] as const;

export const notionDatabasesQueryOptions = (text: string) =>
  queryOptions({
    queryKey: [...notionKey, "databases", text] as const,
    queryFn: () =>
      invokePlanning({ name: "find_notion_databases", args: { text } }),
    // While another text is looked for
    placeholderData: keepPreviousData,
    ...askedToNotion,
  });

export const notionDatabaseColumnsQueryOptions = (dataSourceId: string) =>
  queryOptions({
    queryKey: [...notionKey, "columns", dataSourceId] as const,
    queryFn: () =>
      invokePlanning({
        name: "get_notion_database_columns",
        args: { dataSourceId },
      }),
    ...askedToNotion,
  });

/** The pages of the workspace's database, `dataSourceId`. */
export const notionChantiersQueryOptions = (
  dataSourceId: string,
  onRead: (count: number) => void,
) =>
  queryOptions({
    queryKey: [...notionKey, "pages", dataSourceId] as const,
    queryFn: () => {
      onRead(0);
      return invokePlanning({
        name: "list_notion_chantiers",
        args: { onRead: new Channel(onRead) },
      });
    },
    ...askedToNotion,
  });

/** What can be picked for the sprints: with the columns of `dataSourceId`, else of the best database. */
export const sprintSetupChoicesQueryOptions = (dataSourceId: string | null) =>
  queryOptions({
    queryKey: [...notionKey, "sprintChoices", dataSourceId] as const,
    queryFn: () =>
      invokePlanning({
        name: "get_sprint_setup_choices",
        args: { dataSourceId },
      }),
    ...askedToNotion,
  });

/** The sprints that `setup` would give. */
export const sprintsPreviewQueryOptions = (setup: NotionSprints) =>
  queryOptions({
    queryKey: [...notionKey, "sprintsPreview", setup] as const,
    queryFn: () =>
      invokePlanning({ name: "preview_notion_sprints", args: { setup } }),
    ...askedToNotion,
  });
