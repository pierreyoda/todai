import type { Progress } from "#domains/planning";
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

/** How far these tickets are, as the lists of sprints and of chantiers tell it. */
export const progressOf = (
  tickets: readonly Pick<
    Ticket,
    "completed" | "startedAt" | "notion" | "links"
  >[],
  statuses: readonly Pick<TicketStatus, "name" | "isAlmostDone">[],
): Progress => {
  const almostDone = new Set(
    statuses.filter((it) => it.isAlmostDone).map(({ name }) => name),
  );
  const left = tickets.filter(({ completed }) => !completed);
  const others = left.filter((it) => !almostDone.has(statusNameOf(it) ?? ""));
  return {
    count: tickets.length,
    completedCount: tickets.length - left.length,
    almostDoneCount: left.length - others.length,
    startedCount: others.filter(({ startedAt }) => startedAt).length,
  };
};
