import type { UUID } from "node:crypto";
import { createMutation, useQueryClient } from "@tanstack/svelte-query";
import type { MutationHooks } from "#shared/ipc/mutations.ts";
import { workspaceDataKey } from "#shared/ipc/queryClient.ts";
import type {
  NotionChantiersImport,
  NotionDatabase,
  NotionSprints,
} from "../model/notionTypes";
import type { ChantierFields, SprintFields } from "../model/types";
import { invokePlanning } from "./commands";
import {
  chantiersRefreshKey,
  planningKeys,
  refreshChantiers,
  refreshSprints,
  sprintsRefreshKey,
} from "./queries";

/** What's set of an item: a new one without `id`. */
type Saved<Fields> = { id?: UUID; fields: Fields };

/** Creates a sprint, or changes one. Must be called during component initialization. */
export const createSaveSprintMutation = (
  hooks: MutationHooks<Saved<SprintFields>> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async ({ id, fields: sprint }: Saved<SprintFields>) => {
      if (id)
        await invokePlanning({ name: "update_sprint", args: { id, sprint } });
      else await invokePlanning({ name: "create_sprint", args: { sprint } });
    },
    onSuccess: (_, saved) => {
      hooks.onSuccess?.(undefined, saved);
      return queryClient.invalidateQueries({
        queryKey: planningKeys.sprints(),
      });
    },
  }));
};

/** Creates a chantier, or changes one. Must be called during component initialization. */
export const createSaveChantierMutation = (
  hooks: MutationHooks<Saved<ChantierFields>> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async ({ id, fields: chantier }: Saved<ChantierFields>) => {
      if (id)
        await invokePlanning({
          name: "update_chantier",
          args: { id, chantier },
        });
      else
        await invokePlanning({ name: "create_chantier", args: { chantier } });
    },
    onSuccess: (_, saved) => {
      hooks.onSuccess?.(undefined, saved);
      return queryClient.invalidateQueries({
        queryKey: planningKeys.chantiers(),
      });
    },
  }));
};

/** Completes a chantier, or reopens it. Must be called during component initialization. */
export const createToggleChantierMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (args: { id: UUID; completed: boolean }) =>
      invokePlanning({ name: "toggle_chantier", args }),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: planningKeys.chantiers() }),
  }));
};

/** Deletes a sprint or a chantier: its tickets stay. Must be called during component initialization. */
export const createDeleteGroupMutation = (
  kind: "sprint" | "chantier",
  hooks: MutationHooks<UUID> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (id: UUID) =>
      invokePlanning({ name: `delete_${kind}`, args: { id } }),
    onSuccess: (_, id) => {
      hooks.onSuccess?.(undefined, id);
      // The views of its tickets change too, e.g. the backlog, which they may be back in
      return queryClient.invalidateQueries({ queryKey: workspaceDataKey });
    },
  }));
};

/**
 * Uses a Notion database for the chantiers, or none (`null`). Stays pending until the workspace is up to date: the links
 * of tickets to the pages of this database change too. Must be called during component initialization.
 */
export const createSetNotionDatabaseMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async (database: NotionDatabase | null) => {
      if (database)
        await invokePlanning({
          name: "set_notion_database",
          args: { database },
        });
      else await invokePlanning({ name: "stop_notion_database" });
    },
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: workspaceDataKey }),
  }));
};

/** Imports pages of the Notion database as chantiers. Must be called during component initialization. */
export const createImportChantiersMutation = (
  hooks: MutationHooks<NotionChantiersImport, number> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (picked: NotionChantiersImport) =>
      invokePlanning({
        name: "import_notion_chantiers",
        args: { import: picked },
      }),
    onSuccess: (count, picked) => {
      hooks.onSuccess?.(count, picked);
      // The tickets of a restored chantier are back in it
      return queryClient.invalidateQueries({ queryKey: workspaceDataKey });
    },
  }));
};

/** Asks Notion for all the chantiers now. Must be called during component initialization. */
export const createRefreshChantiersMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => refreshChantiers(queryClient, true),
    // As if it was asked on its own
    onSuccess: (refresh) =>
      queryClient.setQueryData(chantiersRefreshKey, refresh),
  }));
};

/** Links a chantier to the page of Notion at `url`, or unlinks it (`null`). Must be called during component initialization. */
export const createLinkChantierMutation = (
  hooks: MutationHooks<{ id: UUID; url: string | null }> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async ({ id, url }: { id: UUID; url: string | null }) => {
      if (url === null)
        await invokePlanning({ name: "unlink_chantier", args: { id } });
      else await invokePlanning({ name: "link_chantier", args: { id, url } });
    },
    onSuccess: (_, linked) => {
      hooks.onSuccess?.(undefined, linked);
      // Without its page, its tickets aren't synced anymore: some go away
      return queryClient.invalidateQueries({
        queryKey: linked.url === null ? workspaceDataKey : planningKeys.all,
      });
    },
  }));
};

/** Doesn't suggest these pages anymore. Must be called during component initialization. */
export const createDismissSuggestionsMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (pageIds: string[]) =>
      invokePlanning({
        name: "dismiss_notion_suggestions",
        args: { pageIds },
      }),
    onSuccess: () =>
      queryClient.invalidateQueries({
        queryKey: planningKeys.notionDatabase(),
      }),
  }));
};

/**
 * Gets the sprints from a Notion database, or not anymore (`null`). Stays pending until the workspace is up to date.
 * Must be called during component initialization.
 */
export const createSetNotionSprintsMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async (setup: NotionSprints | null) => {
      if (setup)
        await invokePlanning({ name: "set_notion_sprints", args: { setup } });
      else await invokePlanning({ name: "stop_notion_sprints" });
    },
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: workspaceDataKey }),
  }));
};

/** Asks Notion for the sprints now. Must be called during component initialization. */
export const createRefreshSprintsMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => refreshSprints(queryClient, "asked"),
    // As if it was asked on its own
    onSuccess: (refresh) =>
      queryClient.setQueryData(sprintsRefreshKey, refresh),
  }));
};

/** Makes a sprint whose page is gone from Notion the user's. Must be called during component initialization. */
export const createKeepSprintMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (id: UUID) =>
      invokePlanning({ name: "keep_sprint", args: { id } }),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: planningKeys.sprints() }),
  }));
};

/** Moves chantiers that synced sprints added to those of the user. Must be called during component initialization. */
export const createKeepAddedChantiersMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (ids: UUID[]) =>
      invokePlanning({ name: "keep_added_chantiers", args: { ids } }),
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: planningKeys.chantiers() }),
  }));
};

/**
 * Dismisses chantiers that synced sprints added, or brings them back. Must be called during component initialization.
 */
export const createDismissAddedChantiersMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (args: { ids: UUID[]; dismissed: boolean }) =>
      invokePlanning({ name: "dismiss_added_chantiers", args }),
    onSuccess: () => {
      // Its page isn't suggested meanwhile
      void queryClient.invalidateQueries({
        queryKey: planningKeys.notionDatabase(),
      });
      return queryClient.invalidateQueries({
        queryKey: planningKeys.chantiers(),
      });
    },
  }));
};
