import { comparable } from "#shared/utils/text.ts";
import type { RecapPerson } from "./types";

/** Those of `people` whose name has each word of `text`. */
export const findPeople = <Person extends { name: string }>(
  people: readonly Person[],
  text: string,
): Person[] => {
  const words = comparable(text).split(/\s+/);
  return people.filter(({ name }) => {
    const searched = comparable(name);
    return words.every((word) => searched.includes(word));
  });
};

/** `people` once the one `id` is just before the one `before`, or at the end if `null`. */
export const movePerson = <Person extends { id: string }>(
  people: readonly Person[],
  id: string,
  before: string | null,
): Person[] => {
  const moved = people.find((person) => person.id === id);
  if (!moved || before === id) return [...people];
  const others = people.filter((person) => person.id !== id);
  const index = others.findIndex((person) => person.id === before);
  return others.toSpliced(index < 0 ? others.length : index, 0, moved);
};

/** Before whom the person `id` goes, dropped next to the one `targetId`: `null` for the end. */
export const personAfterDrop = (
  people: readonly { id: string }[],
  id: string,
  targetId: string,
  placement: "before" | "after",
): string | null => {
  if (id === targetId || placement === "before") return targetId;
  const others = people.filter((person) => person.id !== id);
  const target = others.findIndex((person) => person.id === targetId);
  return others[target + 1]?.id ?? null;
};

/**
 * Before whom the person `id` goes, moved by one place (`-1` or `1`): `null` for the end. `undefined` if they already are
 * on this side.
 */
export const personAfterStep = (
  people: readonly { id: string }[],
  id: string,
  step: -1 | 1,
): string | null | undefined => {
  const index = people.findIndex((person) => person.id === id);
  const to = index + step;
  if (index < 0 || to < 0 || to >= people.length) return undefined;
  return (step < 0 ? people[to] : people[to + 1])?.id ?? null;
};

/** `people` once the one `id` is the team member `login`: nobody else is then. */
export const withMember = (
  people: readonly RecapPerson[],
  id: string,
  login: string | null,
): RecapPerson[] =>
  people.map((person) => {
    if (person.id === id) return { ...person, githubLogin: login };
    return login !== null && person.githubLogin === login
      ? { ...person, githubLogin: null }
      : person;
  });

/** Whether the next push shares the choice of the people, from what it would publish. */
export const isSelectionToPush = (
  changes: readonly { path: string; state: string }[],
): boolean =>
  changes.some(
    ({ path, state }) => path === "recap.json" && state === "toPush",
  );
