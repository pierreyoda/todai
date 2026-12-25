import type { ProgressState, Weighing } from "#domains/planning";
import { statusNameOf } from "../sync/model/synced";
import type { TicketStatus } from "../sync/model/types";
import type { Ticket } from "./types";

type StatefulTicket = Pick<
  Ticket,
  "completed" | "startedAt" | "notion" | "links" | "estimate"
>;
type KnownStatus = Pick<TicketStatus, "name" | "isAlmostDone" | "isCancelled">;

/** How far each ticket is, and what it weighs, as the backend tells it for the sprints and the chantiers. */
export const createWeighing = (
  statuses: readonly KnownStatus[],
): Weighing<StatefulTicket> => {
  const byName = new Map(statuses.map((status) => [status.name, status]));
  const stateOf = (ticket: StatefulTicket): ProgressState => {
    const status = byName.get(statusNameOf(ticket) ?? "");
    // Even once completed: Notion can have it among the finished ones
    if (status?.isCancelled) return "cancelled";
    if (ticket.completed) return "completed";
    if (status?.isAlmostDone) return "almostDone";
    return ticket.startedAt ? "started" : "left";
  };
  return {
    stateOf,
    // One in minutes doesn't compare with the others
    weightOf: ({ estimate }) =>
      estimate?.unit === "points" ? estimate.value : null,
  };
};
