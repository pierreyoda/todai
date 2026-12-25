import { findPeople } from "./selection";
import type { MissingMember, TeamPerson, TicketPerson } from "./types";

/** Someone who isn't picked, with their username if they're certainly a team member. */
export type PersonToAdd = TicketPerson & { login: string | null };

/** How many of them are shown at once: the search finds the others. */
const MAX_SHOWN = 8;

/** Those who can be added, whose name has `search`: the team members first, then those with the most tickets. */
export const peopleToAdd = (
  everyone: readonly TicketPerson[],
  people: readonly Pick<TeamPerson, "id">[],
  missingMembers: readonly MissingMember[],
  search: string,
): { shown: PersonToAdd[]; hidden: number } => {
  const picked = new Set(people.map(({ id }) => id));
  const logins = new Map(
    missingMembers.map(({ personId, login }) => [personId, login]),
  );
  const others = findPeople(everyone, search)
    .filter(({ id }) => !picked.has(id))
    .map((person) => ({ ...person, login: logins.get(person.id) ?? null }));
  const sorted = [
    ...others.filter(({ login }) => login !== null),
    ...others.filter(({ login }) => login === null),
  ];
  return {
    shown: sorted.slice(0, MAX_SHOWN),
    hidden: Math.max(0, sorted.length - MAX_SHOWN),
  };
};
