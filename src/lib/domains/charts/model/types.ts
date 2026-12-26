import type { UUID } from "node:crypto";
import type { ProgressState } from "#domains/planning";
import type { TicketStatus } from "#domains/tickets";

/** What the charts of a sprint or of a chantier are made of. */
export type PlanningChart = {
  /** Since when the changes of its scope are known: what was before is an estimate. */
  recordedAt: Date;
  /** In the order of the user. */
  statuses: TicketStatus[];
  /** Those that are in it, then those that left it, as they are now. */
  tickets: ChartTicket[];
};

export type ChartTicket = {
  id: UUID;
  title: string;
  /** E.g. "TOD-31". */
  notionId: string | null;
  people: string[];
  chantierId: UUID | null;
  /** Whether it's still in it, and not deleted: the progress is only about those. */
  isHere: boolean;
  state: ProgressState;
  /** In points. `null` without one. */
  weight: number | null;
  isSynced: boolean;
  /** Its status in Notion, among those of the chart. */
  statusId: string | null;
  /** When it got its statuses, for those with a date. */
  dates: { statusId: string; gotAt: Date }[];
  createdAt: Date;
  /** In todai. */
  startedAt: Date | null;
  /** Only if it's completed, and not cancelled. */
  completedAt: Date | null;
  /** Only if it's almost done or completed: never after its completion. */
  almostDoneAt: Date | null;
  /** When it was in it: `joinedAt` is `null` if that was before `recordedAt`, and `leftAt` while it's there. */
  stays: { joinedAt: Date | null; leftAt: Date | null }[];
};

/** What the numbers of the charts are: points, or tickets if none has a weight. */
export type Unit = "points" | "tickets";
