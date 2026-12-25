import { expect, it } from "vitest";
import { peopleToAdd } from "./toAdd";
import type { TicketPerson } from "./types";

const person = (id: string): TicketPerson => ({
  id,
  name: `Person ${id}`,
  isMe: false,
  tickets: 1,
});
const everyone = "abcdefghijkl".split("").map(person);
const idsOf = (people: readonly { id: string }[]) =>
  people.map(({ id }) => id).join("");

it("shows the missing team members first, then the others in their order", () => {
  const missing = [{ personId: "k", login: "kay", name: "Person k" }];
  const { shown, hidden } = peopleToAdd(everyone, [{ id: "a" }], missing, "");
  expect(idsOf(shown)).toBe("kbcdefgh");
  expect(shown[0].login).toBe("kay");
  expect(shown[1].login).toBeNull();
  expect(hidden).toBe(3);
});

it("finds those who aren't shown", () => {
  expect(peopleToAdd(everyone, [], [], "person l")).toEqual({
    shown: [{ ...person("l"), login: null }],
    hidden: 0,
  });
});
