import type { Progress, ProgressSpot } from "#domains/planning";
import type {
  Recap,
  RecapColumn,
  RecapPerson,
  RecapTicket,
  StatusCounts,
} from "./types";

export const countByStatus = (
  tickets: readonly Pick<RecapTicket, "status" | "isAlmostDone">[],
): StatusCounts => {
  const counts = { toDo: 0, inProgress: 0, almostDone: 0, done: 0 };
  for (const { status, isAlmostDone } of tickets) {
    counts[status] += 1;
    if (isAlmostDone) counts.almostDone += 1;
  }
  return counts;
};

export const inProgressOf = (tickets: readonly RecapTicket[]): RecapTicket[] =>
  tickets.filter(({ status }) => status === "inProgress");

export const totalOf = ({ toDo, inProgress, done }: StatusCounts): number =>
  toDo + inProgress + done;

/** `counts`, as the progress of a chantier: it has the almost done ones apart from those in progress. */
export const progressOf = (counts: StatusCounts): Progress => ({
  count: totalOf(counts),
  completedCount: counts.done,
  almostDoneCount: counts.almostDone,
  startedCount: counts.inProgress - counts.almostDone,
});

const stateOf = ({
  status,
  isAlmostDone,
}: RecapTicket): ProgressSpot["state"] => {
  if (status === "inProgress") return isAlmostDone ? "almostDone" : "started";
  return status === "done" ? "completed" : "left";
};

/** Where the ticket `id` is in the progress of `tickets`, if it's one of them. */
export const spotOf = (
  tickets: readonly RecapTicket[],
  id: RecapTicket["id"] | null,
): ProgressSpot | undefined => {
  const ticket = tickets.find((it) => it.id === id);
  if (!ticket) return undefined;
  const state = stateOf(ticket);
  const alike = tickets.filter((it) => stateOf(it) === state);
  return { state, index: alike.indexOf(ticket), count: alike.length };
};

/** Who has a ticket: some of the recap, or else why nobody of it does. */
type Holders = RecapPerson[] | "nobody" | "outside" | "unknown";

/** Tells who of `people` has a ticket, in Notion or in todai. */
const createFindHolders = (
  people: readonly RecapPerson[],
  hasTeam: boolean,
) => {
  const byId = new Map(people.map((person) => [person.id, person]));
  const byLogin = new Map(people.map((it) => [it.githubLogin, it]));
  const me = people.find(({ isMe }) => isMe);
  return ({ assignee, page }: RecapTicket): Holders => {
    const holders = new Set<RecapPerson>();
    for (const id of page?.people ?? []) {
      const person = byId.get(id);
      if (person) holders.add(person);
    }
    const assigned = assignee === null ? undefined : byLogin.get(assignee);
    if (assigned) holders.add(assigned);
    if (holders.size > 0) return [...holders];

    if (page && !page.people) return "unknown";
    if (assignee !== null || page?.people?.length) return "outside";
    // Without a team, the tickets of the workspace are the user's
    return me && !page && !hasTeam ? [me] : "nobody";
  };
};

/** Who has the `tickets` of a sprint: a column for each one of `people`, then one for the tickets that nobody has. */
export const createRecap = (
  tickets: readonly RecapTicket[],
  people: readonly RecapPerson[],
  hasTeam: boolean,
): Recap => {
  const findHolders = createFindHolders(people, hasTeam);
  const byPerson = new Map<RecapPerson | null, RecapTicket[]>(
    people.map((person) => [person, []]),
  );
  const nobody: RecapTicket[] = [];
  const shown: RecapTicket[] = [];
  let outside = 0;
  let unknown = 0;
  for (const ticket of tickets) {
    const holders = findHolders(ticket);
    if (holders === "outside") outside += 1;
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
      counts: countByStatus(held),
    }),
  );
  return { columns, total: countByStatus(shown), outside, unknown };
};
