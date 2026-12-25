import type { UUID } from "node:crypto";
import { createFindHolders } from "./holders";
import type { PeopleTickets, TeamPerson } from "./types";

/** What someone does, in numbers. */
export type Work = {
  /** How many tickets they have in the sprint. */
  tickets: number;
  /** In which chantiers they have tickets. */
  chantiers: ReadonlySet<UUID>;
};

/** What each of `people` does, by their ID: only in the chantiers `shown`, that exist and that the user didn't dismiss. */
export const workByPerson = (
  tickets: readonly PeopleTickets[],
  people: readonly TeamPerson[],
  hasTeam: boolean,
  shown: ReadonlySet<UUID>,
): ReadonlyMap<string, Work> => {
  const works = new Map(
    people.map(({ id }) => [id, { tickets: 0, chantiers: new Set<UUID>() }]),
  );
  const findHolders = createFindHolders(people, hasTeam);
  for (const alike of tickets) {
    const holders = findHolders(alike);
    if (typeof holders === "string") continue;
    for (const { id } of holders) {
      const work = works.get(id);
      if (!work) continue;
      if (alike.isInSprint) work.tickets += alike.count;
      if (alike.chantierId && shown.has(alike.chantierId))
        work.chantiers.add(alike.chantierId);
    }
  }
  return works;
};
