import { describe, expect, it } from "vitest";
import {
  closestTo,
  dotsIn,
  litOf,
  MIN_ANGLE,
  slicesOf,
  spotIn,
} from "./slices";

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

describe("spotIn", () => {
  const slice = { start: 1, end: 3 };

  it("takes its share of the slice", () => {
    const spot = (start: number, size: number, total: number) =>
      spotIn(slice, { start, size, total });
    expect(spot(0, 1, 4)).toEqual({ start: 1, end: 1.5 });
    expect(spot(3, 1, 4)).toEqual({ start: 2.5, end: 3 });
    expect(spot(1, 2, 4)).toEqual({ start: 1.5, end: 2.5 });
    expect(spot(0, 1, 1)).toEqual(slice);
  });

  it("stays large enough to be seen, within the slice", () => {
    const [first, middle, last] = [0, 500, 1000].map((start) =>
      spotIn(slice, { start, size: 1, total: 1001 }),
    );
    expect(first.start).toBe(1);
    expect(last.end).toBeCloseTo(3);
    expect((middle.start + middle.end) / 2).toBeCloseTo(2);
    for (const { start, end } of [first, middle, last])
      expect(end - start).toBeCloseTo(MIN_ANGLE);
  });

  it("is never larger than a small slice", () => {
    const small = { start: 0, end: MIN_ANGLE / 2 };
    expect(spotIn(small, { start: 1, size: 1, total: 2 })).toEqual(small);
  });
});

it("goes to a slice by the shortest way around", () => {
  const first = { start: 0, end: 0.2 };
  const last = { start: FULL - 0.2, end: FULL };
  expect(closestTo(last, first).start).toBeCloseTo(FULL);
  expect(closestTo(first, last).end).toBeCloseTo(0);
  expect(closestTo(first, { start: 1, end: 2 })).toEqual({ start: 1, end: 2 });
  // Once it went past the top already
  const past = { start: FULL + 0.3, end: FULL + 0.5 };
  expect(closestTo(past, first).start).toBeCloseTo(FULL);
});

describe("litOf", () => {
  it("lights the start of a slice, enough to be seen", () => {
    const slice = { start: 1, end: 3 };
    expect(litOf(slice, 0.5)).toEqual({ start: 1, end: 2 });
    expect(litOf(slice, 0)).toEqual({ start: 1, end: 1 });
    expect(litOf(slice, 1)).toEqual(slice);
    expect(litOf(slice, 0.001).end).toBeCloseTo(1 + MIN_ANGLE / 2);
  });
});

describe("dotsIn", () => {
  const ring = { inner: 40, outer: 55, step: 5 };
  const slice = { start: 1, end: 2 };

  it("fills the slice with rows of dots that fade out", () => {
    const dots = dotsIn(slice, ring);
    // 10 in the middle row, 9 in the others
    expect(dots).toHaveLength(28);
    for (const { x, y, angle, opacity } of dots) {
      expect(angle).toBeGreaterThan(slice.start);
      expect(angle).toBeLessThan(slice.end);
      expect(Math.hypot(x, y)).toBeGreaterThan(ring.inner);
      expect(Math.hypot(x, y)).toBeLessThan(ring.outer);
      expect(opacity).toBeGreaterThan(0.35);
      expect(opacity).toBeLessThan(1);
    }
    expect(dots[0]?.opacity).toBeGreaterThan(dots[8]?.opacity ?? 1);
  });

  it("has a dot in each row of the smallest one", () => {
    expect(dotsIn({ start: 0, end: 0.01 }, ring)).toHaveLength(3);
  });
});
