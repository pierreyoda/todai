import type { UUID } from "node:crypto";
import { createQuery, useQueryClient } from "@tanstack/svelte-query";
import { dateToTodaiDate } from "#core/time";
import {
  notionDatabaseQueryOptions,
  type Sprint,
  sprintsQueryOptions,
} from "#domains/planning";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import { Selection } from "#shared/utils/selection.svelte.ts";
import { invalidateTickets } from "../../api/queries";
import type { NotionOption } from "../../links/model/types";
import type { Ticket, TicketScope } from "../../model/types";
import { changeNotionTicket } from "../api/mutations";
import {
  bulkEditQueryOptions,
  previewSprintChange,
  sprintColumnQueryOptions,
} from "../api/queries";
import { type Choice, planChanges, sprintChoices } from "../model/changes";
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
  /** Only on the page of a chantier: on that of a sprint, all of them have the same one. */
  const hasSprints = $derived(getScope().kind === "chantier" && !!edit);
  const column = createQuery(() => ({
    ...sprintColumnQueryOptions,
    enabled: hasSprints,
  }));
  const sprints = createQuery(() => ({
    ...sprintsQueryOptions,
    enabled: hasSprints,
  }));
  const choices = $derived(
    hasSprints && column.data
      ? sprintChoices(sprints.data ?? [], dateToTodaiDate(new Date()))
      : [],
  );
  /** Those that can be selected. */
  const pickable = $derived(edit ? getShown().filter((it) => it.notion) : []);
  const selection = new Selection<UUID>(() => pickable.map(({ id }) => id));
  let run = $state.raw<BulkRun | null>(null);
  let problem = $state<string | null>(null);

  return {
    /** What it changes: nothing if it isn't available. */
    get edit() {
      return edit;
    },
    /** The sprints that the tickets can be put in: empty if theirs can't be changed here. */
    get sprints() {
      return choices;
    },
    /** All those of the workspace, to name them. */
    get allSprints() {
      return sprints.data ?? [];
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
    /** Why what it does couldn't be shown the last time, if so. */
    get problem() {
      return problem;
    },
    /**
     * Shows what giving `option` and `sprint` (`null` for none) to the selected tickets does, without changing any yet:
     * what's `undefined` stays.
     */
    review: async ({
      option,
      sprint,
    }: {
      option?: NotionOption;
      sprint?: Sprint | null;
    }) => {
      if (!edit) return;
      const tickets = pickable.filter(({ id }) => selection.has(id));
      const isSingle = !!column.data?.isSingle;
      const choice: Choice = {
        ...(option && { option: { column: edit.column, to: option } }),
        ...(sprint !== undefined && { sprint: { to: sprint, isSingle } }),
      };
      problem = null;
      try {
        const previews = choice.sprint
          ? await previewSprintChange({
              ticketIds: tickets.map(({ id }) => id),
              sprintId: choice.sprint.to?.id ?? null,
              isSingle,
            })
          : [];
        run = new BulkRun(
          planChanges(
            tickets,
            choice,
            database.data?.tickets,
            previews,
            sprints.data,
          ),
          changeNotionTicket,
        );
      } catch (error) {
        problem = error instanceof Error ? error.message : String(error);
      }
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
