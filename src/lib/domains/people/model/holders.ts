import type { Held, TeamPerson } from "./types";

/**
 * Who has a ticket: some of the people of the team, or else why none of them does.
 * - `others`: only people who aren't picked;
 * - `nobody`: no one, neither in Notion nor in todai;
 * - `unknown`: it's in Notion, but this workspace didn't read who has it yet.
 */
export type Holders<Person> = Person[] | "others" | "nobody" | "unknown";

/** Tells who of `people` has a ticket, in Notion or in todai: the one rule for it, whatever shows it. */
export const createFindHolders = <
  Person extends Pick<TeamPerson, "id" | "isMe" | "githubLogin">,
>(
  people: readonly Person[],
  hasTeam: boolean,
) => {
  const byId = new Map(people.map((person) => [person.id, person]));
  const byLogin = new Map(people.map((it) => [it.githubLogin, it]));
  const me = people.find(({ isMe }) => isMe);
  return ({ assignee, isSynced, people: ids }: Held): Holders<Person> => {
    const holders = new Set<Person>();
    for (const id of ids ?? []) {
      const person = byId.get(id);
      if (person) holders.add(person);
    }
    const assigned = assignee === null ? undefined : byLogin.get(assignee);
    if (assigned) holders.add(assigned);
    if (holders.size > 0) return [...holders];

    if (isSynced && !ids) return "unknown";
    if (assignee !== null || ids?.length) return "others";
    // Without a team, the tickets of the workspace are the user's
    return me && !isSynced && !hasTeam ? [me] : "nobody";
  };
};
