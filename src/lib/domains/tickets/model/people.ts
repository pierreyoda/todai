import type { ProgressState, Weighing } from "#domains/planning";
import { statusNameOf } from "../sync/model/synced";
import type { TicketStatus } from "../sync/model/types";
import type { Ticket } from "./types";

/** Whose tickets of a sprint are shown. */
export const PEOPLE = ["everyone", "mine"] as const;
export type People = (typeof PEOPLE)[number];

/** Whether `ticket` is the user's: a regular one always is, a synced one if it's among `myIds`. */
export const isMine = (
  { id, notion }: Pick<Ticket, "id" | "notion">,
  myIds: ReadonlySet<string>,
): boolean => !notion || myIds.has(id);

type StatefulTicket = Pick<
  Ticket,
  "completed" | "startedAt" | "notion" | "links" | "estimate"
>;
type AlmostDoneStatus = Pick<TicketStatus, "name" | "isAlmostDone">;

/** How far each ticket is, and what it weighs, as the backend tells it for the sprints and the chantiers. */
export const createWeighing = (
  statuses: readonly AlmostDoneStatus[],
): Weighing<StatefulTicket> => {
  const almostDone = new Set(
    statuses.filter((it) => it.isAlmostDone).map(({ name }) => name),
  );
  const stateOf = (ticket: StatefulTicket): ProgressState => {
    if (ticket.completed) return "completed";
    if (almostDone.has(statusNameOf(ticket) ?? "")) return "almostDone";
    return ticket.startedAt ? "started" : "left";
  };
  return {
    stateOf,
    // One in minutes doesn't compare with the others
    weightOf: ({ estimate }) =>
      estimate?.unit === "points" ? estimate.value : null,
  };
};
