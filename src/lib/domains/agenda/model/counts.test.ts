import { describe, expect, it } from "vitest";

import { formatMatchCounts, formatTodoCounts } from "./counts";

describe("formatTodoCounts", () => {
  it.each([
    [5, 3, "5 todos · 3 done"],
    [1, 0, "1 todo · 0 done"],
    [0, 0, "0 todos · 0 done"],
  ])("formats %i todos with %i done as %j", (count, completedCount, label) => {
    expect(formatTodoCounts(count, completedCount)).toBe(label);
  });
});

describe("formatMatchCounts", () => {
  it.each([
    [5, 1, "5 todos · 1 note"],
    [1, 2, "1 todo · 2 notes"],
    [3, 0, "3 todos"],
    [0, 1, "1 note"],
  ])("formats %i todos and %i notes as %j", (todoCount, noteCount, label) => {
    expect(formatMatchCounts(todoCount, noteCount)).toBe(label);
  });
});
