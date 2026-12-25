import { describe, expect, it } from "vitest";
import type { ProgressState, WeightCount } from "./types";
import {
  cancelledPercent,
  completedPercent,
  describeUnweighted,
  litShares,
  progressAmong,
  progressParts,
  spotAmong,
  typicalWeight,
  withWeights,
} from "./weights";

type Item = { state: ProgressState; weight: number | null };

const WEIGHING = {
  stateOf: ({ state }: Item) => state,
  weightOf: ({ weight }: Item) => weight,
};

/** A ticket for each of `weights`. */
const items = (state: ProgressState, ...weights: (number | null)[]): Item[] =>
  weights.map((weight) => ({ state, weight }));

const progressOf = (...tickets: Item[][]) =>
  progressAmong(tickets.flat(), WEIGHING);

/** `count` tickets, without listing them. */
const many = (
  state: ProgressState,
  weight: number | null,
  count: number,
): WeightCount => ({ state, weight, count });

describe("typicalWeight", () => {
  const typical = (...weights: (number | null)[]) =>
    typicalWeight(weights.map((weight) => ({ weight })));

  it("is the weight in the middle, whatever their order", () => {
    expect(typical(13, 1, 5)).toBe(5);
    expect(typical(8)).toBe(8);
    // Not in alphabetical order
    expect(typical(13, 2, 21)).toBe(13);
  });

  it("is between the two in the middle of an even number", () => {
    expect(typical(8, 1, 3, 5)).toBe(4);
    expect(typical(2, 3)).toBe(2.5);
    expect(typical(5, 5, 5, 13)).toBe(5);
  });

  it("ignores the tickets without a weight", () => {
    expect(typical(null, 3, null, 8, 5, null)).toBe(5);
  });

  it("isn't moved by a huge ticket, as an average would be", () => {
    expect(typical(1, 2, 2, 3, 89)).toBe(2);
  });

  it("is the same for all without any weight", () => {
    expect(typical()).toBe(1);
    expect(typical(null, null)).toBe(1);
  });

  it("takes as many tickets as each weight has", () => {
    const weights = [
      { weight: 13, count: 2 },
      { weight: 2, count: 5 },
      { weight: null, count: 100 },
      { weight: 5, count: 1 },
    ];
    expect(typicalWeight(weights)).toBe(2);
    // As many on each side: between them
    const halves = [
      { weight: 8, count: 3 },
      { weight: 3, count: 3 },
    ];
    expect(typicalWeight(halves)).toBe(5.5);
  });
});

it("gives a weight to those without one only", () => {
  expect(withWeights(items("left", null, 8), 5)).toEqual(items("left", 5, 8));
});

describe("progressAmong", () => {
  it("counts the tickets by state, and by weight", () => {
    const progress = progressOf(
      items("completed", 5, 5, null),
      items("almostDone", 5),
      items("started", null),
      items("left", 3, null, 3),
    );
    expect(progress).toEqual({
      count: 8,
      completedCount: 3,
      almostDoneCount: 1,
      startedCount: 1,
      cancelledCount: 0,
      weights: [
        many("completed", 5, 2),
        many("completed", null, 1),
        many("almostDone", 5, 1),
        many("started", null, 1),
        many("left", 3, 2),
        many("left", null, 1),
      ],
    });
  });

  it("is empty without tickets", () => {
    expect(progressOf()).toMatchObject({ count: 0, weights: [] });
  });
});

describe("progressParts", () => {
  it("weighs each part, from the completed one to the one that's left", () => {
    const progress = progressOf(
      items("left", 2),
      items("started", 3, 3),
      items("almostDone", 8),
      items("completed", 1, 3),
    );
    expect(progressParts(progress)).toEqual([
      { state: "completed", count: 2, weight: 4, share: 20 },
      { state: "almostDone", count: 1, weight: 8, share: 40 },
      { state: "started", count: 2, weight: 6, share: 30 },
      { state: "left", count: 1, weight: 2, share: 10 },
      { state: "cancelled", count: 0, weight: 0, share: 0 },
    ]);
  });

  it("counts a ticket without a weight as the median of all the others, not only of its part", () => {
    const [completed, , , left] = progressParts(
      progressOf(items("completed", null, 2), items("left", 5, 13)),
    );
    expect(completed).toMatchObject({ count: 2, weight: 7 });
    expect(left).toMatchObject({ count: 2, weight: 18 });
  });

  it("is in proportion to the number of tickets if none has a weight, or if they're all the same", () => {
    for (const weight of [null, 1, 8]) {
      const weights = [many("completed", weight, 1), many("left", weight, 3)];
      expect(progressParts({ weights }).map(({ share }) => share)).toEqual([
        25, 0, 0, 75, 0,
      ]);
    }
  });

  it("keeps the empty ones, even without tickets", () => {
    expect(progressParts({ weights: [] })).toEqual(
      ["completed", "almostDone", "started", "left", "cancelled"].map(
        (state) => ({
          state,
          count: 0,
          weight: 0,
          share: 0,
        }),
      ),
    );
  });

  it("always adds up to the whole", () => {
    const states = ["completed", "almostDone", "started", "left"] as const;
    const scale = [null, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89];
    for (let seed = 1; seed <= 200; seed++) {
      const tickets = Array.from({ length: seed }, (_, i) => ({
        state: states[(i * seed + (i >> 2)) % 4],
        weight: scale[(i * 7 + seed) % scale.length],
      }));
      const parts = progressParts(progressOf(tickets));
      const sum = (key: "count" | "share") =>
        parts.reduce((total, part) => total + part[key], 0);
      expect(sum("count")).toBe(seed);
      expect(sum("share")).toBeCloseTo(100, 8);
    }
  });
});

describe("completedPercent", () => {
  it("depends on the weights, not on the number of tickets", () => {
    const progress = progressOf(items("completed", 1, 1, 1), items("left", 97));
    expect(completedPercent(progress)).toBe(3);
  });

  it("only is for the completed tickets", () => {
    const progress = progressOf(
      items("completed", 5),
      items("almostDone", 5),
      items("started", 5),
      items("left", 5),
    );
    expect(completedPercent(progress)).toBe(25);
  });

  it("is 100 only once all are completed", () => {
    const weights = [many("completed", 100, 1138), many("left", 1, 1)];
    expect(completedPercent({ weights })).toBe(99);
    expect(completedPercent({ weights: weights.slice(0, 1) })).toBe(100);
    expect(completedPercent({ weights: [many("completed", null, 3)] })).toBe(
      100,
    );
  });

  it("is exact when it's whole", () => {
    // 29 / 50 * 100 is 57.99999999999999
    const percentOf = (completed: number, count: number) =>
      completedPercent({
        weights: [
          many("completed", null, completed),
          many("left", null, count - completed),
        ],
      });
    expect(percentOf(29, 50)).toBe(58);
    for (let percent = 0; percent <= 100; percent++)
      expect(percentOf(percent, 100)).toBe(percent);
  });

  it("is 0 without tickets", () => {
    expect(completedPercent({ weights: [] })).toBe(0);
  });
});

describe("describeUnweighted", () => {
  const describe = (...weights: (number | null)[]) =>
    describeUnweighted(progressOf(items("left", ...weights)));

  it("tells what the tickets without a weight count as", () => {
    expect(describe(5, null, null)).toBe(
      "2 tickets without a weight count as 5 points each",
    );
    expect(describe(1, null)).toBe(
      "1 ticket without a weight counts as 1 point",
    );
    expect(describe(2, 3, null)).toBe(
      "1 ticket without a weight counts as 2.5 points",
    );
  });

  it("has nothing to tell when they all have one, or when none has", () => {
    expect(describe(3, 5)).toBeUndefined();
    expect(describe(null, null)).toBeUndefined();
    expect(describe()).toBeUndefined();
  });
});

describe("spotAmong", () => {
  it("finds a ticket among what those in the same state weigh", () => {
    const tickets = [
      ...items("left", 2),
      ...items("started", 13),
      ...items("left", 5, 1),
    ];
    const spot = (index: number) =>
      spotAmong(tickets, tickets[index], WEIGHING);
    expect(spot(0)).toEqual({ state: "left", start: 0, size: 2, total: 8 });
    expect(spot(2)).toEqual({ state: "left", start: 2, size: 5, total: 8 });
    expect(spot(3)).toEqual({ state: "left", start: 7, size: 1, total: 8 });
    expect(spot(1)).toEqual({
      state: "started",
      start: 0,
      size: 13,
      total: 13,
    });
  });

  it("fits the part that it's in, with tickets without a weight too", () => {
    const tickets = [
      ...items("left", null, 3),
      ...items("completed", 8, 5, null),
    ];
    const parts = progressParts(progressAmong(tickets, WEIGHING));
    const spots = tickets.map((it) => spotAmong(tickets, it, WEIGHING));
    expect(spots[0]).toEqual({ state: "left", start: 0, size: 5, total: 8 });
    for (const { state, total } of spots)
      expect(parts.find((part) => part.state === state)?.weight).toBe(total);
    const sizes = spots.reduce((sum, { size }) => sum + size, 0);
    expect(sizes).toBe(parts.reduce((sum, { weight }) => sum + weight, 0));
  });
});

describe("litShares", () => {
  it("tells what some tickets take of each part, by weight", () => {
    const [mine, other, unweighted, started] = [
      ...items("completed", 1, 3, null),
      ...items("started", 3),
    ];
    const all = [mine, other, unweighted, started].filter((it) => !!it);
    // The one without a weight counts as 3, the median of all of them
    expect(
      litShares(all, (it) => it === mine || it === unweighted, WEIGHING),
    ).toEqual({
      completed: 4 / 7,
      almostDone: 0,
      started: 0,
      left: 0,
      cancelled: 0,
    });
  });
});

describe("the cancelled tickets", () => {
  const progress = progressOf(
    items("completed", 5),
    items("left", 5),
    items("cancelled", 5, 10),
  );

  it("are out of the progress of the others", () => {
    expect(progress).toMatchObject({
      count: 2,
      completedCount: 1,
      cancelledCount: 2,
    });
    expect(completedPercent(progress)).toBe(50);
  });

  it("are told on the same scale, and among all of them", () => {
    expect(progressParts(progress).at(-1)).toEqual({
      state: "cancelled",
      count: 2,
      weight: 15,
      share: 150,
    });
    expect(cancelledPercent(progress)).toBe(60);
    expect(cancelledPercent(progressOf())).toBe(0);
  });

  it("can be alone", () => {
    const alone = progressOf(items("cancelled", 3, null));
    expect(alone.count).toBe(0);
    expect(completedPercent(alone)).toBe(0);
    expect(progressParts(alone).at(-1)?.share).toBe(100);
    expect(cancelledPercent(alone)).toBe(100);
  });

  it("don't matter without a weight, but theirs tell the typical one", () => {
    const some = progressOf(items("left", 3), items("cancelled", null));
    expect(describeUnweighted(some)).toBeUndefined();
    const others = progressOf(items("left", null), items("cancelled", 8));
    expect(describeUnweighted(others)).toBe(
      "1 ticket without a weight counts as 8 points",
    );
  });
});
