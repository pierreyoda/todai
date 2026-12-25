import { expect, it } from "vitest";
import {
  describeCounts,
  describeDays,
  describeLeft,
  formatDue,
  leftWords,
  plural,
  summaryWords,
} from "./words";

it("counts things", () => {
  expect(plural(1, "ticket")).toBe("1 ticket");
  expect(plural(3, "ticket")).toBe("3 tickets");
  expect(plural(2, "person", "people")).toBe("2 people");
});

it("tells what's left", () => {
  expect(
    describeLeft({
      toDo: 2,
      inProgress: 1,
      almostDone: 0,
      done: 4,
      cancelled: 0,
    }),
  ).toBe("1 in progress");
  expect(
    describeLeft({
      toDo: 2,
      inProgress: 0,
      almostDone: 0,
      done: 4,
      cancelled: 0,
    }),
  ).toBe("2 to do");
  expect(
    describeLeft({
      toDo: 0,
      inProgress: 0,
      almostDone: 0,
      done: 4,
      cancelled: 0,
    }),
  ).toBe("Done");
});

it("tells the almost done tickets apart from those in progress", () => {
  const counts = {
    toDo: 3,
    inProgress: 5,
    almostDone: 2,
    done: 1,
    cancelled: 0,
  };
  expect(leftWords(counts)).toEqual([
    "2 almost done",
    "3 in progress",
    "3 to do",
  ]);
  expect(describeLeft(counts)).toBe("3 in progress");
  expect(describeLeft({ ...counts, inProgress: 2 })).toBe("2 almost done");
  expect(describeCounts(counts)).toBe(
    "1 done, 2 almost done, 3 in progress, 3 to do",
  );
});

it("tells all the numbers but the zeros", () => {
  expect(
    describeCounts({
      toDo: 3,
      inProgress: 2,
      almostDone: 0,
      done: 1,
      cancelled: 0,
    }),
  ).toBe("1 done, 2 in progress, 3 to do");
  expect(
    describeCounts({
      toDo: 0,
      inProgress: 0,
      almostDone: 0,
      done: 4,
      cancelled: 0,
    }),
  ).toBe("4 done");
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

it("tells what's cancelled last, or alone", () => {
  const none = { toDo: 0, inProgress: 0, almostDone: 0, done: 0, cancelled: 0 };
  const some = { ...none, toDo: 2, cancelled: 1 };
  expect(describeCounts(some)).toBe("2 to do, 1 cancelled");
  expect(summaryWords(some)).toEqual(["2 to do", "1 cancelled"]);
  const finished = { ...none, done: 3, cancelled: 1 };
  expect(describeLeft(finished)).toBe("Done");
  expect(summaryWords(finished)).toEqual(["Done", "1 cancelled"]);
  const dropped = { ...none, cancelled: 2 };
  expect(describeLeft(dropped)).toBe("Cancelled");
  expect(summaryWords(dropped)).toEqual(["Cancelled"]);
});
