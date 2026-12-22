import { describe, expect, it } from "vitest";
import { isAssignedAs, validFilter } from "./assignees";

const members = [{ login: "octocat", githubId: 1, name: "Mona" }];

describe("isAssignedAs", () => {
  it("tells apart the tickets of a member, those of nobody, and all of them", () => {
    const [hers, nobodys] = [{ assignee: "octocat" }, { assignee: null }];
    expect(isAssignedAs(hers, { assignee: "octocat" })).toBe(true);
    expect(isAssignedAs(nobodys, { assignee: "octocat" })).toBe(false);
    expect(isAssignedAs(hers, { assignee: null })).toBe(false);
    expect(isAssignedAs(nobodys, { assignee: null })).toBe(true);
    expect(isAssignedAs(hers, null)).toBe(true);
  });
});

describe("validFilter", () => {
  it("keeps the filters that the team can have", () => {
    for (const filter of [{ assignee: "octocat" }, { assignee: null }])
      expect(validFilter(filter, members)).toBe(filter);
    expect(validFilter({ assignee: "hubot" }, members)).toBeNull();
    expect(validFilter(null, members)).toBeNull();
  });

  it("drops them all in a local workspace", () => {
    expect(validFilter({ assignee: null }, [])).toBeNull();
    expect(validFilter({ assignee: "octocat" }, [])).toBeNull();
  });
});
