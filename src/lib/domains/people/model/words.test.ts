import { expect, it } from "vitest";
import { describeLinks, plural } from "./words";

it("counts in words", () => {
  expect(plural(1, "ticket")).toBe("1 ticket");
  expect(plural(0, "ticket")).toBe("0 tickets");
  expect(plural(2, "more person", "more people")).toBe("2 more people");
});

it("tells who is linked to GitHub, and who's to confirm", () => {
  const people = [{ githubLogin: "tom" }, { githubLogin: null }];
  expect(describeLinks(people, 1)).toBe(
    "1 of 2 linked to GitHub · 1 to confirm",
  );
  expect(describeLinks(people, 0)).toBe("1 of 2 linked to GitHub");
});
