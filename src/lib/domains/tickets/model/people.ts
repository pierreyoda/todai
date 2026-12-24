import type { Progress, ProgressSpot } from "#domains/planning";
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
  "completed" | "startedAt" | "notion" | "links"
>;
type AlmostDoneStatus = Pick<TicketStatus, "name" | "isAlmostDone">;

/** Tells the part of the progress that a ticket is in, as the lists of sprints and of chantiers count it. */
export const createStateOf = (statuses: readonly AlmostDoneStatus[]) => {
  const almostDone = new Set(
    statuses.filter((it) => it.isAlmostDone).map(({ name }) => name),
  );
  return (ticket: StatefulTicket): ProgressSpot["state"] => {
    if (ticket.completed) return "completed";
    if (almostDone.has(statusNameOf(ticket) ?? "")) return "almostDone";
    return ticket.startedAt ? "started" : "left";
  };
};

/** How far these tickets are, as the lists of sprints and of chantiers tell it. */
export const progressOf = (
  tickets: readonly StatefulTicket[],
  statuses: readonly AlmostDoneStatus[],
): Progress => {
  const counts = { completed: 0, almostDone: 0, started: 0, left: 0 };
  for (const state of tickets.map(createStateOf(statuses))) counts[state] += 1;
  return {
    count: tickets.length,
    completedCount: counts.completed,
    almostDoneCount: counts.almostDone,
    startedCount: counts.started,
  };
};
