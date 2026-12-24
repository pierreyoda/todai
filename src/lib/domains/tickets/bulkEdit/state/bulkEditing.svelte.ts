import type { UUID } from "node:crypto";
import { createQuery, useQueryClient } from "@tanstack/svelte-query";
import { notionDatabaseQueryOptions } from "#domains/planning";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import { Selection } from "#shared/utils/selection.svelte.ts";
import { invalidateTickets } from "../../api/queries";
import type { NotionOption } from "../../links/model/types";
import type { Ticket, TicketScope } from "../../model/types";
import { setNotionOption } from "../api/mutations";
import { bulkEditQueryOptions } from "../api/queries";
import { planChanges } from "../model/changes";
import { BulkRun } from "./bulkRun.svelte";

/**
 * Changes several tickets of a list in Notion at once: those that the user selects, among those `getShown` gives, in
 * their order. Must be called during component initialization.
 */
export const createBulkEditing = (
  getScope: () => TicketScope,
  getShown: () => readonly Ticket[],
) => {
  const queryClient = useQueryClient();
  const hasSynced = $derived(
    getScope().kind === "chantier" || getScope().kind === "sprint",
  );
  const workspace = createQuery(() => activeWorkspaceQueryOptions);
  const database = createQuery(() => ({
    ...notionDatabaseQueryOptions,
    enabled: hasSynced,
  }));
  const query = createQuery(() => ({
    ...bulkEditQueryOptions,
    enabled: hasSynced,
  }));
  const edit = $derived(
    hasSynced && isConnected(workspace.data, "notion") ? query.data : null,
  );
  /** Those that can be selected. */
  const pickable = $derived(edit ? getShown().filter((it) => it.notion) : []);
  const selection = new Selection<UUID>(() => pickable.map(({ id }) => id));
  let run = $state.raw<BulkRun | null>(null);

  return {
    /** What it changes: nothing if it isn't available. */
    get edit() {
      return edit;
    },
    selection,
    get pickableCount() {
      return pickable.length;
    },
    /** The user's name in Notion. */
    get me() {
      return workspace.data?.notion?.name;
    },
    /** Those to confirm, then as they're changed: `null` until then. */
    get run() {
      return run;
    },
    /** Shows what setting the selected tickets to `option` does, without changing any yet. */
    review: (option: NotionOption) => {
      if (!edit) return;
      const tickets = pickable.filter(({ id }) => selection.has(id));
      run = new BulkRun(
        planChanges(tickets, edit.column, option, database.data?.tickets),
        setNotionOption,
      );
    },
    /** Once some are changed: only those that aren't as asked stay selected. */
    refresh: () => {
      if (!run) return;
      const settled = [...run.done, ...run.plan.same.map(({ id }) => id)];
      for (const id of settled) if (selection.has(id)) selection.toggle(id);
      void invalidateTickets(queryClient);
    },
    close: () => (run = null),
  };
};
