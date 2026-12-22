import { keepPreviousData, queryOptions } from "@tanstack/svelte-query";
import { Channel } from "@tauri-apps/api/core";
import { workspaceDataKey } from "#shared/ipc/queryClient.ts";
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
