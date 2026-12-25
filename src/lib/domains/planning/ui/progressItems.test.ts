import { describe, expect, it } from "vitest";
import type { Progress, WeightCount } from "../model/types";
import { progressBar, progressItems, progressRing } from "./progressItems";

const progressOf = (...weights: WeightCount[]): Progress => {
  const count = (state: WeightCount["state"]) =>
    weights
      .filter((it) => it.state === state)
      .reduce((sum, it) => sum + it.count, 0);
  return {
    count: count("completed") + count("left"),
    completedCount: count("completed"),
    almostDoneCount: 0,
    startedCount: 0,
    cancelledCount: count("cancelled"),
    weights,
  };
};
const many = (state: WeightCount["state"], count: number): WeightCount => ({
  state,
  count,
  weight: null,
});

describe("progressBar", () => {
  it("has the cancelled tickets after it, on the same scale", () => {
    const bar = progressBar(
      progressOf(many("completed", 1), many("left", 3), many("cancelled", 1)),
    );
    expect(bar.parts.map(({ key, size }) => [key, size])).toEqual([
      ["completed", 25],
      ["almostDone", 0],
      ["started", 0],
    ]);
    expect(bar).toMatchObject({
      max: 100,
      aside: { key: "cancelled", size: 25, fill: "dotted" },
    });
  });

  it("only has them if there's nothing else", () => {
    expect(progressBar(progressOf(many("cancelled", 2)))).toMatchObject({
      max: 0,
      aside: { size: 100 },
    });
  });

  it("has nothing after it without any", () => {
    for (const progress of [progressOf(), progressOf(many("left", 1))]) {
      const bar = progressBar(progress);
      expect(bar.max).toBe(100);
      expect(bar.aside).toBeUndefined();
    }
  });
});

it("only has the cancelled tickets in a chart if there are some", () => {
  const keysOf = (progress: Progress) =>
    progressItems(progress, "red").map(({ key }) => key);
  expect(keysOf(progressOf(many("left", 1)))).not.toContain("cancelled");
  const progress = progressOf(many("left", 1), many("cancelled", 2));
  expect(progressItems(progress, "red").at(-1)).toMatchObject({
    key: "cancelled",
    value: 2,
    fill: "dotted",
  });
});

it("tells in a ring and in words only what there is, but for the tickets to do", () => {
  const ring = progressRing(
    progressOf(
      many("completed", 1),
      many("started", 2),
      many("left", 1),
      many("cancelled", 1),
    ),
  );
  expect(ring).toMatchObject({ percent: 25, ghost: 20 });
  expect(ring.parts.map(({ size }) => size)).toEqual([25, 0, 50]);
  expect(ring.facts).toEqual([
    { label: "in progress", count: 2, fill: "striped" },
    { label: "cancelled", count: 1, fill: "dotted" },
  ]);
  expect(progressRing(progressOf(many("left", 1))).facts).toEqual([]);
});
