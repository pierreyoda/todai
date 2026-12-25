import { createFindHolders, type Held, type TeamPerson } from "#domains/people";
import {
  type ProgressSpot,
  type ProgressState,
  progressAmong,
  spotAmong,
  typicalWeight,
  type Weighing,
  withWeights,
} from "#domains/planning";
import type {
  Recap,
  RecapColumn,
  RecapStatus,
  RecapTicket,
  StatusCounts,
  Summary,
} from "./types";

export const countByStatus = (
  tickets: readonly Pick<RecapTicket, "status" | "isAlmostDone">[],
): StatusCounts => {
  const counts = {
    toDo: 0,
    inProgress: 0,
    almostDone: 0,
    done: 0,
    cancelled: 0,
  };
  for (const { status, isAlmostDone } of tickets) {
    counts[status] += 1;
    if (isAlmostDone) counts.almostDone += 1;
  }
  return counts;
};

export const inProgressOf = (tickets: readonly RecapTicket[]): RecapTicket[] =>
  tickets.filter(({ status }) => status === "inProgress");

/** Those that aren't cancelled. */
export const keptOf = <T extends Pick<RecapTicket, "status">>(
  tickets: readonly T[],
): T[] => tickets.filter(({ status }) => status !== "cancelled");

export const totalOf = ({
  toDo,
  inProgress,
  done,
  cancelled,
}: StatusCounts): number => toDo + inProgress + done + cancelled;

const STATES = {
  toDo: "left",
  inProgress: "started",
  done: "completed",
  cancelled: "cancelled",
} as const satisfies Record<RecapStatus, ProgressState>;

const WEIGHING: Weighing<RecapTicket> = {
  stateOf: ({ status, isAlmostDone }) =>
    isAlmostDone ? "almostDone" : STATES[status],
  weightOf: ({ weight }) => weight,
};

export const summaryOf = (tickets: readonly RecapTicket[]): Summary => ({
  counts: countByStatus(tickets),
  progress: progressAmong(tickets, WEIGHING),
});

/** Where the ticket `id` is in the progress of `tickets`, if it's one of them. */
export const spotOf = (
  tickets: readonly RecapTicket[],
  id: RecapTicket["id"] | null,
): ProgressSpot | undefined => {
  const ticket = tickets.find((it) => it.id === id);
  return ticket && spotAmong(tickets, ticket, WEIGHING);
};

const heldOf = ({ assignee, page }: RecapTicket): Held => ({
  assignee,
  isSynced: page !== null,
  people: page?.people ?? null,
});

/**
 * Who has the `tickets` of a sprint: a column for each one of `people`, then one for the tickets that nobody has. Those
 * without a weight get what they count as in the whole sprint: they weigh the same in each column.
 */
export const createRecap = (
  tickets: readonly RecapTicket[],
  people: readonly TeamPerson[],
  hasTeam: boolean,
): Recap => {
  const findHolders = createFindHolders(people, hasTeam);
  const byPerson = new Map<TeamPerson | null, RecapTicket[]>(
    people.map((person) => [person, []]),
  );
  const nobody: RecapTicket[] = [];
  const shown: RecapTicket[] = [];
  let outside = 0;
  let unknown = 0;
  for (const ticket of withWeights(tickets, typicalWeight(tickets))) {
    const holders = findHolders(heldOf(ticket));
    if (holders === "others") outside += 1;
    else if (holders === "unknown") unknown += 1;
    else {
      shown.push(ticket);
      if (holders === "nobody") nobody.push(ticket);
      else for (const person of holders) byPerson.get(person)?.push(ticket);
    }
  }
  if (nobody.length > 0) byPerson.set(null, nobody);
  const columns = [...byPerson].map(
    ([person, held]): RecapColumn => ({
      person,
      tickets: held,
      ...summaryOf(held),
    }),
  );
  return { columns, total: summaryOf(shown), outside, unknown };
};
