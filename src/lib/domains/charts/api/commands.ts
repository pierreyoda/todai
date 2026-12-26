import type { SyncScope } from "#domains/tickets";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type { PlanningChart } from "../model/types";

type ChartCommands = {
  /** What the charts of a sprint or of a chantier are made of. Doesn't ask Notion. */
  get_planning_chart: { args: { scope: SyncScope }; returns: PlanningChart };
};

export const invokeCharts = createInvoker<ChartCommands>("chart command");
