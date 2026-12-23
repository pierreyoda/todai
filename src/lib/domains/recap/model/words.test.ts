import { describe, expect, it } from "vitest";
import {
  describeCounts,
  describeDays,
  describeLeft,
  formatDue,
  plural,
  shortNames,
} from "./words";

it("counts things", () => {
  expect(plural(1, "ticket")).toBe("1 ticket");
  expect(plural(3, "ticket")).toBe("3 tickets");
  expect(plural(2, "person", "people")).toBe("2 people");
});

it("tells what's left", () => {
  expect(describeLeft({ toDo: 2, inProgress: 1, done: 4 })).toBe(
    "1 in progress",
  );
  expect(describeLeft({ toDo: 2, inProgress: 0, done: 4 })).toBe("2 to do");
  expect(describeLeft({ toDo: 0, inProgress: 0, done: 4 })).toBe("Done");
});

it("tells all the numbers but the zeros", () => {
  expect(describeCounts({ toDo: 3, inProgress: 2, done: 1 })).toBe(
    "1 done, 2 in progress, 3 to do",
  );
  expect(describeCounts({ toDo: 0, inProgress: 0, done: 4 })).toBe("4 done");
});

it("gives the year of a due day only if it's another one", () => {
  expect(formatDue("2026-12-20", "2026-12-23")).toBe("Dec 20");
  expect(formatDue("2025-12-20", "2026-12-23")).toBe("Dec 20, 2025");
});

it.each([
  ["2026-12-23", "12 days left"],
  ["2027-01-03", "1 day left"],
  ["2027-01-04", "Last day"],
  ["2027-01-05", "Ended yesterday"],
  ["2026-12-13", "Starts tomorrow"],
  ["2026-12-01", "Starts Mon, Dec 14, 2026"],
])("on %s, says: %s", (today, words) => {
  const sprint = { startDay: "2026-12-14", endDay: "2027-01-04" };
  expect(describeDays(sprint, today)).toBe(words);
});

describe("shortNames", () => {
  it("keeps the names of those with the same first name", () => {
    const people = ["Mona Petit", "Zoe Martin", "Zoe Faure", " Ada "];
    const names = shortNames(people.map((name) => ({ id: name, name })));
    expect([...names.values()]).toEqual([
      "Mona",
      "Zoe Martin",
      "Zoe Faure",
      "Ada",
    ]);
  });
});
