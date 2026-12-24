import { describe, expect, it } from "vitest";
import { MIN_ANGLE, slicesOf } from "./slices";

const FULL = 2 * Math.PI;
const sizes = (values: number[], minAngle?: number) =>
  slicesOf(values, minAngle).map(({ start, end }) => end - start);

describe("slicesOf", () => {
  it("is in proportion to the values, one after the other", () => {
    const slices = slicesOf([2, 1, 1]);
    expect(slices[0]).toEqual({ start: 0, end: FULL / 2 });
    expect(slices[1].start).toBe(slices[0].end);
    expect(slices[1].end).toBeCloseTo((3 / 4) * FULL);
    expect(slices[2].start).toBe(slices[1].end);
    expect(slices[2].end).toBeCloseTo(FULL);
  });

  it("is a full one for the only value", () => {
    expect(slicesOf([0, 5, 0])).toEqual([
      { start: 0, end: 0 },
      { start: 0, end: FULL },
      { start: FULL, end: FULL },
    ]);
  });

  it("is empty without values", () => {
    expect(slicesOf([])).toEqual([]);
    expect(sizes([0, 0])).toEqual([0, 0]);
  });

  it("enlarges the small ones, at the expense of the others", () => {
    const [large, small, none, other] = sizes([1000, 1, 0, 500]);
    expect(small).toBeCloseTo(MIN_ANGLE);
    expect(none).toBe(0);
    expect(large).toBeCloseTo(2 * other);
    expect(large + small + other).toBeCloseTo(FULL);
  });

  it("enlarges those that become too small because of the others", () => {
    // 10% each at least: the second one has 10.5%, until the third one takes some of it
    const result = sizes([890, 105, 5], FULL / 10);
    expect(result[1]).toBeCloseTo(FULL / 10);
    expect(result[2]).toBeCloseTo(FULL / 10);
    expect(result[0]).toBeCloseTo((8 / 10) * FULL);
  });

  it("is as large for all when there are too many", () => {
    const result = sizes([5, 1, 1, 1], FULL / 2);
    for (const size of result) expect(size).toBeCloseTo(FULL / 4);
  });
});
