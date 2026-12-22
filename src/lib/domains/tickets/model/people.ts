import type { Ticket } from "./types";

/** Whose tickets of a sprint are shown. */
export const PEOPLE = ["everyone", "mine"] as const;
export type People = (typeof PEOPLE)[number];

/** Whether `ticket` is the user's: a regular one always is, a synced one if it's among `myIds`. */
export const isMine = (
  { id, notion }: Pick<Ticket, "id" | "notion">,
  myIds: ReadonlySet<string>,
): boolean => !notion || myIds.has(id);

/** How far these tickets are. */
export const progressOf = (tickets: readonly Pick<Ticket, "completed">[]) => ({
  count: tickets.length,
  completedCount: tickets.filter(({ completed }) => completed).length,
});
