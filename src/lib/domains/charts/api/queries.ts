import { queryOptions } from "@tanstack/svelte-query";
import { planningKeys } from "#domains/planning";
import type { SyncScope } from "#domains/tickets";
import { invokeCharts } from "./commands";

/** As the progress that they detail, they're refreshed when tickets, sprints, chantiers or statuses change. */
export const planningChartQueryOptions = (scope: SyncScope) =>
  queryOptions({
    queryKey: [...planningKeys.all, "chart", scope.kind, scope.id] as const,
    queryFn: () =>
      invokeCharts({ name: "get_planning_chart", args: { scope } }),
    // They depend on the time too
    staleTime: 0,
    refetchOnWindowFocus: true,
  });
