import { describe, expect, it } from "vitest";
import {
  findPeople,
  isSelectionToPush,
  movePerson,
  personAfterDrop,
  personAfterStep,
  withMember,
} from "./people";

const people = ["a", "b", "c"].map((id) => ({ id }));
const ids = (list: readonly { id: string }[]) =>
  list.map(({ id }) => id).join("");

describe("findPeople", () => {
  const named = [{ name: "Zoé Martin" }, { name: "Tom Weber" }];

  it("ignores accents and uppercase", () => {
    expect(findPeople(named, "zoe")).toEqual([named[0]]);
    expect(findPeople(named, " WEB tôm")).toEqual([named[1]]);
    expect(findPeople(named, "zoe weber")).toEqual([]);
  });

  it("gives everyone without a text", () => {
    expect(findPeople(named, "  ")).toEqual(named);
  });
});

describe("movePerson", () => {
  it("puts a person before another one, or at the end", () => {
    expect(ids(movePerson(people, "c", "a"))).toBe("cab");
    expect(ids(movePerson(people, "a", "c"))).toBe("bac");
    expect(ids(movePerson(people, "a", null))).toBe("bca");
  });

  it("changes nothing for someone unknown, or before themself", () => {
    expect(ids(movePerson(people, "x", "a"))).toBe("abc");
    expect(ids(movePerson(people, "b", "b"))).toBe("abc");
  });
});

describe("personAfterDrop", () => {
  const drop = (id: string, target: string, placement: "before" | "after") =>
    ids(movePerson(people, id, personAfterDrop(people, id, target, placement)));

  it("goes next to the person it's dropped on", () => {
    expect(drop("a", "b", "after")).toBe("bac");
    expect(drop("a", "c", "after")).toBe("bca");
    expect(drop("c", "b", "before")).toBe("acb");
    expect(drop("c", "a", "after")).toBe("acb");
  });

  it("stays there when dropped on itself", () => {
    expect(drop("b", "b", "after")).toBe("abc");
  });
});

describe("personAfterStep", () => {
  const step = (id: string, by: -1 | 1) => {
    const before = personAfterStep(people, id, by);
    return before === undefined ? null : ids(movePerson(people, id, before));
  };

  it("moves by one place", () => {
    expect(step("a", 1)).toBe("bac");
    expect(step("b", 1)).toBe("acb");
    expect(step("c", -1)).toBe("acb");
  });

  it("goes no further than the sides", () => {
    expect(step("a", -1)).toBeNull();
    expect(step("c", 1)).toBeNull();
  });
});

describe("withMember", () => {
  const person = (id: string, githubLogin: string | null) => ({
    id,
    name: id,
    isMe: false,
    githubLogin,
  });

  it("gives a member to one person only", () => {
    const before = [person("a", "mona"), person("b", null), person("c", null)];
    expect(withMember(before, "b", "mona")).toEqual([
      person("a", null),
      person("b", "mona"),
      person("c", null),
    ]);
    expect(withMember(before, "b", null)).toEqual(before);
  });
});

describe("isSelectionToPush", () => {
  const change = (path: string, state = "toPush") => ({ path, state });

  it("is only about the people, until they're pushed", () => {
    expect(isSelectionToPush([])).toBe(false);
    expect(isSelectionToPush([change("team.json")])).toBe(false);
    expect(isSelectionToPush([change("team.json"), change("recap.json")])).toBe(
      true,
    );
    expect(isSelectionToPush([change("recap.json", "inReview")])).toBe(false);
  });
});
