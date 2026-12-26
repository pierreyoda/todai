import { describe, expect, it } from "vitest";
import { axisTicks, columnAt, labelsThatFit, spread } from "./axes";

describe("axisTicks", () => {
  it.each([
    [0, [0, 1]],
    [1, [0, 1]],
    [3, [0, 1, 2, 3]],
    [9, [0, 5, 10]],
    [30, [0, 10, 20, 30]],
    [60, [0, 20, 40, 60]],
    [100, [0, 25, 50, 75, 100]],
    [214, [0, 100, 200, 300]],
    [1234, [0, 500, 1000, 1500]],
  ])("goes to %i or a little more", (max, ticks) => {
    expect(axisTicks(max)).toEqual(ticks);
  });
});

describe("labelsThatFit", () => {
  it("leaves out those that touch the previous one, or go out", () => {
    const labels = [5, 20, 40, 60, 95].map((x) => ({ x, width: 20 }));
    expect(labelsThatFit(labels, { from: 0, to: 100 })).toEqual([
      false,
      true,
      false,
      true,
      false,
    ]);
  });
});

describe("spread", () => {
  const range = { gap: 10, min: 0, max: 100 };

  it("leaves those that are far enough", () => {
    expect(spread([50, 10], range)).toEqual([50, 10]);
  });

  it("moves the others away, in the same order", () => {
    expect(spread([52, 50], range)).toEqual([60, 50]);
    expect(spread([99, 98, 97], range)).toEqual([100, 90, 80]);
    expect(spread([-5, 0], range)).toEqual([0, 10]);
  });
});

describe("columnAt", () => {
  it("is about the end of what's pointed", () => {
    const places = [0, 10, 20];
    expect([-5, 0, 1, 10, 11, 50].map((x) => columnAt(places, x))).toEqual([
      0, 0, 1, 1, 2, 2,
    ]);
  });
});
