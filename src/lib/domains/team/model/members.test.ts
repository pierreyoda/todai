import { describe, expect, it } from "vitest";
import {
  accountChange,
  describeScope,
  initials,
  memberName,
  sortedMembers,
} from "./members";

const member = (login: string, name: string | null = null) => ({
  login,
  name,
  githubId: 1,
});

describe("memberName", () => {
  it("falls back to the username", () => {
    expect(memberName(member("octocat", "Mona Lisa"))).toBe("Mona Lisa");
    expect(memberName(member("octocat", " "))).toBe("octocat");
    expect(memberName(member("octocat"))).toBe("octocat");
  });
});

describe("initials", () => {
  it("takes the first letters of the first and last words", () => {
    expect(initials("Mona Lisa Octocat")).toBe("MO");
    expect(initials("octocat")).toBe("O");
    expect(initials("the-octocat")).toBe("TO");
    expect(initials("élodie")).toBe("É");
    expect(initials("")).toBe("?");
  });
});

describe("sortedMembers", () => {
  it("puts the user first, then sorts by name", () => {
    const members = [member("zoe"), member("b", "Ada"), member("me", "Zed")];
    const logins = (me?: string) =>
      sortedMembers(members, me).map(({ login }) => login);
    expect(logins("me")).toEqual(["me", "b", "zoe"]);
    expect(logins()).toEqual(["b", "me", "zoe"]);
  });
});

describe("accountChange", () => {
  it("compares usernames as GitHub does", () => {
    const team = { login: "octocat" };
    expect(accountChange(team, { githubLogin: "OctoCat" })).toBeUndefined();
    expect(accountChange(team, { githubLogin: "hubot" })).toEqual({
      linked: "octocat",
      connected: "hubot",
    });
    expect(accountChange(team, {})).toEqual({
      linked: "octocat",
      connected: null,
    });
  });

  it("is about teams only", () => {
    expect(accountChange(null, { githubLogin: "hubot" })).toBeUndefined();
    expect(accountChange({ login: "octocat" }, undefined)).toBeUndefined();
  });
});

describe("describeScope", () => {
  const nothing = { tickets: 0, sprints: 0, chantiers: 0, tags: 0 };

  it("always tells the tickets, and the rest if any", () => {
    expect(describeScope(nothing)).toBe("0 tickets");
    expect(describeScope({ ...nothing, tickets: 1, tags: 2 })).toBe(
      "1 ticket and 2 tags",
    );
    expect(
      describeScope({ tickets: 1200, sprints: 1, chantiers: 3, tags: 2 }),
    ).toBe("1,200 tickets, 1 sprint, 3 chantiers and 2 tags");
  });
});
