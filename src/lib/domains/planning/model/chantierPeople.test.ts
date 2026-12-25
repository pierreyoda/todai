import type { UUID } from "node:crypto";
import { expect, it } from "vitest";
import type { PeopleTickets, TeamPerson } from "#domains/people";
import { peopleOfChantier, ticketsByChantier } from "./chantierPeople";

const tickets = (
  chantierId: string | null,
  people: string[],
  changes: Partial<PeopleTickets> = {},
): PeopleTickets => ({
  chantierId: chantierId as UUID | null,
  people,
  assignee: null,
  isSynced: true,
  isInSprint: false,
  state: "left",
  weight: null,
  count: 1,
  ...changes,
});
const person = (id: string): TeamPerson => ({
  id,
  name: id,
  isMe: false,
  githubLogin: null,
});
const chantier = (id: string, isDismissed = false) => ({
  id: id as UUID,
  isDismissed,
});

it("keeps the tickets of the chantiers listed, with the weight they have in their progress", () => {
  const groups = ticketsByChantier(
    [
      tickets("map", ["Zoe"], { weight: 5, state: "completed" }),
      tickets("map", ["Tom"]),
      tickets("crane", ["Tom"]),
      tickets("old", ["Tom"]),
      tickets(null, ["Tom"]),
    ],
    [chantier("map"), chantier("crane"), chantier("old", true)],
  );
  expect(
    [...groups].map(([id, group]) => [id, group.map(({ weight }) => weight)]),
  ).toEqual([
    ["map", [5, 5]],
    ["crane", [1]],
  ]);
  expect(groups.get("map" as UUID)?.[0]?.state).toBe("completed");
});

it("leaves the cancelled tickets out of who works on a chantier", () => {
  const cancelled = tickets("map", ["Zoe"], { state: "cancelled" });
  const [group = []] = ticketsByChantier(
    [cancelled, tickets("map", ["Tom"])],
    [chantier("map")],
  ).values();
  const people = peopleOfChantier(group, {
    teammatesOf: (some) =>
      some.flatMap(({ people }) => (people ?? []).map(person)),
    isActive: true,
    isShown: () => true,
    isPersonPressed: () => true,
  });
  expect(people.teammates.map(({ name }) => name)).toEqual(["Tom"]);
  expect(people.pressed?.count).toBe(1);
  expect(people.pressed?.lit.cancelled).toBe(1);
});

it("tells who works on a chantier, and what's of those who are pressed", () => {
  const [group = []] = ticketsByChantier(
    [
      tickets("map", ["Zoe"], { count: 3, weight: 2 }),
      tickets("map", ["Tom"], { count: 1, weight: 2 }),
    ],
    [chantier("map")],
  ).values();
  const zoe = person("Zoe");
  const tom = person("Tom");
  const filter = {
    teammatesOf: () => [zoe, tom],
    isActive: true,
    isShown: ({ people }: { people: readonly string[] | null }) =>
      !!people?.includes("Zoe"),
    isPersonPressed: ({ id }: TeamPerson) => id === "Zoe",
  };
  const people = peopleOfChantier(group, filter);
  expect(people.teammates.map(({ name, faded }) => [name, faded])).toEqual([
    ["Zoe", false],
    ["Tom", true],
  ]);
  expect(people.pressed).toEqual({
    count: 3,
    lit: { completed: 0, almostDone: 0, started: 0, left: 0.75, cancelled: 0 },
  });
  expect(
    peopleOfChantier(group, { ...filter, isActive: false }).pressed,
  ).toBeUndefined();
});
