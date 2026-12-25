import type { UUID } from "node:crypto";
import type { TeamPerson } from "#domains/people";
import type { Chantier } from "#domains/planning";
import type { RecapStatus, RecapTicket } from "./types";

/** Made-up people, chantiers and tickets, for the tests. */

export const person = (
  id: string,
  githubLogin: string | null = null,
  isMe = false,
): TeamPerson => ({ id, name: id, isMe, githubLogin });

/** A ticket only in todai, unless it has a `page`. */
export const ticket = (
  id: string,
  values: Partial<RecapTicket> & { chantier?: string } = {},
): RecapTicket => {
  const { chantier, ...rest } = values;
  return {
    id: id as UUID,
    title: id,
    chantierId: (chantier ?? null) as UUID | null,
    status: "toDo",
    isAlmostDone: false,
    weight: null,
    assignee: null,
    page: null,
    ...rest,
  };
};

/** The page of a ticket that `people` have in Notion. */
export const pageOf = (...people: string[]) => ({
  url: "https://www.notion.so/x",
  people,
});

/** As many tickets of `chantier` as `statuses`. */
export const ticketsIn = (
  chantier: string | undefined,
  ...statuses: RecapStatus[]
): RecapTicket[] =>
  statuses.map((status, index) =>
    ticket(`${chantier}-${index}`, { status, chantier }),
  );

export const chantier = (
  id: string,
  values: Partial<Chantier> = {},
): Chantier => ({
  id: id as UUID,
  name: id,
  description: null,
  color: "#38bdf8",
  count: 0,
  completedCount: 0,
  almostDoneCount: 0,
  startedCount: 0,
  cancelledCount: 0,
  weights: [],
  completedAt: null,
  notion: null,
  fromSprint: false,
  isDismissed: false,
  ...values,
});
