import { describe, expect, it } from "vitest";
import { type DotSpace, lanesOf, stacksOf } from "./dots";

const dot = (x: number, values: Partial<DotSpace> = {}): DotSpace => ({
  x,
  before: 6,
  after: 6,
  lanes: 0,
  ...values,
});

describe("lanesOf", () => {
  it("keeps on the line those that don't touch", () => {
    expect(lanesOf([dot(0), dot(12), dot(24)])).toEqual([0, 0, 0]);
  });

  it("puts the others around it", () => {
    expect(lanesOf([dot(0), dot(0), dot(0), dot(5)])).toEqual([0, 1, -1, 2]);
  });

  it("leaves room for a number, and for a large one", () => {
    expect(lanesOf([dot(0, { after: 20 }), dot(18)])).toEqual([0, 1]);
    expect(lanesOf([dot(0), dot(5, { lanes: 1 })])).toEqual([2, 0]);
  });
});

describe("stacksOf", () => {
  it("only puts together those that are too many at a place", () => {
    const values = [4, 1, 4, 2, 2, 2, 2, 2, 2];
    const stacks = stacksOf(values.map((value) => ({ value })));
    expect(stacks.map((it) => it.map(({ value }) => value))).toEqual([
      [1],
      [2, 2, 2, 2, 2, 2],
      [4],
      [4],
    ]);
  });
});
