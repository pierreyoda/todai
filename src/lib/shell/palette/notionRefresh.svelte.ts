import type { UUID } from "node:crypto";
import { createQuery } from "@tanstack/svelte-query";
import {
  createRefreshChantiersMutation,
  createRefreshSprintsMutation,
  describeNotionProblem,
  notionDatabaseQueryOptions,
} from "#domains/planning";
import {
  createRefreshTicketsMutation,
  describeObstacle,
  ticketSyncQueryOptions,
} from "#domains/tickets";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import { toasts } from "#shared/utils/toasts.svelte.ts";

/**
 * Asks Notion for everything that the workspace gets from it, but the tickets of the chantiers: only those of the one on
 * the screen, if any. Must be called during component initialization.
 */
export const createNotionRefresh = (
  getOptions: () => { enabled: boolean; chantierId: UUID | undefined },
) => {
  const { enabled, chantierId } = $derived(getOptions());
  const workspace = createQuery(() => activeWorkspaceQueryOptions);
  const isNotionConnected = $derived(isConnected(workspace.data, "notion"));
  const database = createQuery(() => ({
    ...notionDatabaseQueryOptions,
    enabled: enabled && isNotionConnected,
  }));
  const scope = $derived({
    kind: "chantier" as const,
    id: chantierId ?? ("" as UUID),
  });
  const sync = createQuery(() => ({
    ...ticketSyncQueryOptions(scope),
    enabled: enabled && isNotionConnected && !!chantierId,
  }));

  const sprints = createRefreshSprintsMutation();
  const chantiers = createRefreshChantiersMutation();
  /** The one that's asked: the user can be on another page once Notion answers. */
  let asked = $state.raw<{ kind: "chantier"; id: UUID }>({
    kind: "chantier",
    id: "" as UUID,
  });
  const tickets = createRefreshTicketsMutation(() => asked);
  let isRunning = false;

  return {
    get isAvailable() {
      return isNotionConnected && !!database.data;
    },
    get isLoading() {
      return database.isLoading || sync.isLoading;
    },
    /** It can take some seconds: a message then tells how it went. */
    run: async () => {
      if (isRunning) return;
      isRunning = true;
      const isSynced = !!chantierId && !!sync.data?.isOn;
      if (isSynced) asked = scope;
      const answers = await Promise.allSettled([
        sprints.mutateAsync(),
        chantiers.mutateAsync(),
        ...(isSynced ? [tickets.mutateAsync()] : []),
      ]);
      isRunning = false;
      const problems = answers.flatMap((answer) => {
        if (answer.status === "rejected")
          return describeNotionProblem({
            kind: "failed",
            message: String(answer.reason),
          }).text;
        const { value } = answer;
        if (value.problem) return describeNotionProblem(value.problem).text;
        return "obstacle" in value && value.obstacle
          ? describeObstacle(value.obstacle)
          : [];
      });
      // Often the same for all
      const [problem] = problems;
      if (problem) toasts.show(problem, { tone: "error" });
      else toasts.show("Up to date with Notion");
    },
  };
};
