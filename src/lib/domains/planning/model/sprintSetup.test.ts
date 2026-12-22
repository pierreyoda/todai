import { describe, expect, it } from "vitest";
import type { FoundSprint, SprintColumns } from "./notionTypes";
import {
  describeChange,
  hasSprintsLeft,
  pickedSprints,
  suggestedDates,
} from "./sprintSetup";

const start = { id: "s", name: "Start" };
const end = { id: "e", name: "End" };
const columns: SprintColumns = {
  title: "Sprints",
  dates: [end, start],
  suggested: { start, end },
};

describe("pickedSprints", () => {
  it("has the columns picked, as named", () => {
    expect(pickedSprints("db", columns, suggestedDates(columns))).toEqual({
      dataSourceId: "db",
      title: "Sprints",
      startColumn: start,
      endColumn: end,
    });
  });

  it("uses both days of the start column without another one", () => {
    for (const picked of [
      { start: "s", end: null },
      { start: "s", end: "s" },
      { start: "s", end: "gone" },
    ])
      expect(pickedSprints("db", columns, picked)?.endColumn).toBeNull();
  });

  it("needs a start", () => {
    const none = { ...columns, dates: [], suggested: null };
    expect(pickedSprints("db", none, suggestedDates(none))).toBeNull();
  });
});

const found: FoundSprint = {
  name: "Sprint 3",
  startDay: "2027-01-04",
  endDay: "2027-01-15",
  change: "new",
};

it("tells whether some sprints aren't over", () => {
  expect(hasSprintsLeft([found], "2027-01-15")).toBe(true);
  expect(hasSprintsLeft([found], "2027-01-16")).toBe(false);
  expect(hasSprintsLeft([], "2027-01-15")).toBe(false);
});

it("tells what each sprint changes", () => {
  expect(describeChange(found)).toBe("New");
  expect(describeChange({ ...found, change: "known" })).toBe(
    "Already in todai",
  );
  expect(
    describeChange({ ...found, change: "linked", sprintName: "Mine" }),
  ).toBe("Your sprint Mine becomes it");
});
