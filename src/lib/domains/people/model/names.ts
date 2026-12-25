import { groupBy } from "#shared/utils/groupBy.ts";
import type { TeamPerson } from "./types";

/** How to call each of `people` by their ID: by their first name, unless several have it. */
export const shortNames = (
  people: readonly Pick<TeamPerson, "id" | "name">[],
): ReadonlyMap<string, string> => {
  const firstName = (name: string) => name.trim().split(/\s+/)[0] ?? name;
  const byFirstName = groupBy(people, ({ name }) => firstName(name));
  return new Map(
    people.map(({ id, name }) => {
      const first = firstName(name);
      const isOnly = byFirstName.get(first)?.length === 1;
      return [id, isOnly ? first : name];
    }),
  );
};
