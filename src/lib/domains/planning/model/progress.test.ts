import { describe, expect, it } from "vitest";
import { completedPercent, progressParts, spotAmong } from "./progress";

const progress = (
  count: number,
  completedCount: number,
  almostDoneCount = 0,
  startedCount = 0,
) => ({ count, completedCount, almostDoneCount, startedCount });

describe("progressParts", () => {
  it("has each ticket once, from the completed ones to those left", () => {
    expect(progressParts(progress(48, 21, 8, 9))).toEqual([
      { state: "completed", count: 21 },
      { state: "almostDone", count: 8 },
      { state: "started", count: 9 },
      { state: "left", count: 10 },
    ]);
  });

  it("keeps the empty ones", () => {
    expect(progressParts(progress(2, 2)).map(({ count }) => count)).toEqual([
      2, 0, 0, 0,
    ]);
  });
});

it("finds a ticket among those in the same state", () => {
  const states = ["left", "started", "left", "completed", "left"] as const;
  const items = states.map((state) => ({ state }));
  const spot = (index: number) =>
    spotAmong(items, items[index], ({ state }) => state);
  expect(spot(2)).toEqual({ state: "left", index: 1, count: 3 });
  expect(spot(3)).toEqual({ state: "completed", index: 0, count: 1 });
});

describe("completedPercent", () => {
  it("is 100 only once all are completed", () => {
    expect(completedPercent(progress(1139, 1138))).toBe(99);
    expect(completedPercent(progress(1139, 1139))).toBe(100);
  });

  it("is 0 without tickets", () => {
    expect(completedPercent(progress(0, 0))).toBe(0);
  });
});
