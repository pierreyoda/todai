import type { UUID } from "node:crypto";
import { SvelteSet } from "svelte/reactivity";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import {
  createDismissAddedChantiersMutation,
  createKeepAddedChantiersMutation,
} from "../api/mutations";
import { countChantiers } from "../model/notionImport";
import type { Chantier } from "../model/types";

const nameAll = (chantiers: readonly Chantier[]): string =>
  chantiers.length === 1
    ? `“${chantiers[0].name}”`
    : countChantiers(chantiers.length);

/**
 * What the user does of the chantiers that the synced sprints added, one or several at once: it's told by a toast, as
 * they leave for another place, maybe out of sight. Each gives whether it was done. Must be called during component
 * initialization.
 */
export const createAddedActions = () => {
  const keep = createKeepAddedChantiersMutation();
  const dismissal = createDismissAddedChantiersMutation();
  const pending = new SvelteSet<UUID>();

  const run = async (
    chantiers: readonly Chantier[],
    action: (ids: UUID[]) => Promise<unknown>,
    failure: string,
  ): Promise<boolean> => {
    const ids = chantiers.map(({ id }) => id);
    for (const id of ids) pending.add(id);
    try {
      await action(ids);
      return true;
    } catch {
      toasts.show(`Could not ${failure} ${nameAll(chantiers)}`, {
        tone: "error",
      });
      return false;
    } finally {
      for (const id of ids) pending.delete(id);
    }
  };

  const restore = (chantiers: readonly Chantier[]) =>
    run(
      chantiers,
      (ids) => dismissal.mutateAsync({ ids, dismissed: false }),
      "restore",
    );

  return {
    isPending: ({ id }: Chantier): boolean => pending.has(id),
    /** Moves them to those of the user. */
    keep: async (chantiers: readonly Chantier[]) => {
      const done = await run(chantiers, (ids) => keep.mutateAsync(ids), "move");
      if (done) toasts.show(`Moved ${nameAll(chantiers)} to your chantiers`);
      return done;
    },
    dismiss: async (chantiers: readonly Chantier[]) => {
      const done = await run(
        chantiers,
        (ids) => dismissal.mutateAsync({ ids, dismissed: true }),
        "dismiss",
      );
      if (done)
        toasts.show(`Dismissed ${nameAll(chantiers)}`, {
          action: { label: "Undo", onClick: () => void restore(chantiers) },
        });
      return done;
    },
    /** Brings dismissed ones back. */
    restore,
  };
};

export type AddedActions = ReturnType<typeof createAddedActions>;
