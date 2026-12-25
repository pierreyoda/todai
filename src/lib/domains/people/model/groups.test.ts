import { describe, expect, it } from "vitest";
import {
  type Counted,
  groupsOf,
  keysOf,
  ME,
  totalOf,
  validKeys,
  withUser,
} from "./groups";
import type { TeamPerson } from "./types";

const person = (id: string, changes: Partial<TeamPerson> = {}): TeamPerson => ({
  id,
  name: `${id} Martin`,
  isMe: false,
  githubLogin: null,
  ...changes,
});
const tickets = (keys: string[], changes: Partial<Counted> = {}): Counted => ({
  keys,
  count: 1,
  weight: 1,
  isCompleted: false,
  ...changes,
});

const zoe = person("Zoe");
const nora = person("Nora", { isMe: true });

describe("groupsOf", () => {
  it("counts the tickets of each one, in the order of the people", () => {
    const groups = groupsOf(
      [
        tickets(["nobody"]),
        tickets(["Zoe", ME], { isCompleted: true, weight: 3 }),
        tickets(["Zoe"], { count: 2, weight: 3 }),
      ],
      [zoe, person("Tom"), nora],
      new Set(),
    );
    expect(groups).toEqual([
      {
        key: "Zoe",
        person: zoe,
        name: "Zoe",
        count: 3,
        completedCount: 1,
        percent: 33,
      },
      {
        key: ME,
        person: nora,
        name: "Nora",
        count: 1,
        completedCount: 1,
        percent: 100,
      },
      {
        key: "nobody",
        person: null,
        name: "Nobody",
        count: 1,
        completedCount: 0,
        percent: 0,
      },
    ]);
  });

  it("keeps those that are pressed, even without a ticket", () => {
    const groups = groupsOf([], [zoe, nora], new Set(["Zoe", "others"]));
    expect(groups.map(({ name, count }) => [name, count])).toEqual([
      ["Zoe", 0],
      ["Others", 0],
    ]);
  });
});

it("counts a ticket once for several people", () => {
  const all = [
    tickets(["Zoe", "Tom"], { isCompleted: true }),
    tickets(["Tom"]),
  ];
  const isPressed = (keys: readonly string[]) =>
    keys.some((key) => key === "Zoe" || key === "Tom");
  expect(totalOf(all, isPressed)).toEqual({
    count: 2,
    completedCount: 1,
    percent: 50,
  });
});

it("tells the groups of a ticket", () => {
  expect(keysOf([zoe, nora])).toEqual(["Zoe", ME]);
  expect(keysOf("unknown")).toEqual(["unknown"]);
});

it("forgets who was removed", () => {
  expect(validKeys(["Zoe", "Tom", ME, "nobody"], [zoe])).toEqual([
    "Zoe",
    ME,
    "nobody",
  ]);
});

describe("withUser", () => {
  const user = { id: "u", name: "Nora Lind", login: "nora" };

  it("puts the user first, unless they're already there", () => {
    expect(withUser([zoe], user)).toEqual([
      { id: "u", name: "Nora Lind", isMe: true, githubLogin: "nora" },
      zoe,
    ]);
    expect(withUser([zoe, nora], user)).toEqual([zoe, nora]);
  });

  it("does without their name", () => {
    const [me] = withUser([], { id: undefined, name: undefined, login: null });
    expect(me).toMatchObject({ id: ME, name: "You" });
  });
});
