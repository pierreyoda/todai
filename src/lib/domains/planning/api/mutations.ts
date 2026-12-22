import type { UUID } from "node:crypto";
import { createMutation, useQueryClient } from "@tanstack/svelte-query";
import type { MutationHooks } from "#shared/ipc/mutations.ts";
import { workspaceDataKey } from "#shared/ipc/queryClient.ts";
import type { ChantierFields, SprintFields } from "../model/types";
import { invokePlanning } from "./commands";
import { planningKeys } from "./queries";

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
