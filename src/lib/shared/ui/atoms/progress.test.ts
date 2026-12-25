import { describe, expect, it } from "vitest";
import {
  ARC_GAP,
  arcsOf,
  dotsOf,
  MIN_ARC,
  MIN_SPOT,
  percentOf,
  spotExtent,
  stripesOf,
} from "./progress";

describe("spotExtent", () => {
  const part = { start: 20, end: 120 };

  it("takes its share of its part", () => {
    expect(spotExtent(part, { start: 1, size: 2, total: 4 })).toEqual({
      left: 45,
      width: 50,
    });
  });

  it("stays large enough to be seen, within its part", () => {
    const at = (start: number) =>
      spotExtent(part, { start, size: 1, total: 1000 });
    expect(at(0)).toEqual({ left: 20, width: MIN_SPOT });
    expect(at(999)).toEqual({ left: 120 - MIN_SPOT, width: MIN_SPOT });
  });

  it("takes the whole part of what weighs nothing", () => {
    expect(spotExtent(part, { start: 0, size: 0, total: 0 })).toEqual({
      left: 20,
      width: 100,
    });
  });
});

it("gives percents within the limits", () => {
  expect(percentOf(2, 5)).toBe(40);
  expect(percentOf(7, 5)).toBe(100);
  expect(percentOf(-1, 5)).toBe(0);
  expect(percentOf(0, 0)).toBe(0);
});

describe("arcsOf", () => {
  it("is the share of an only value", () => {
    expect(arcsOf([3], 4)).toEqual([{ start: 0, length: 75 }]);
    expect(arcsOf([4], 4)).toEqual([{ start: 0, length: 100 }]);
    expect(arcsOf([0], 4)).toEqual([{ start: 0, length: 0 }]);
    expect(arcsOf([0], 0)).toEqual([{ start: 0, length: 0 }]);
  });

  it("separates several ones, which fill the circle", () => {
    const [large, none, small] = arcsOf([999, 0, 1], 0);
    expect(none.length).toBe(0);
    expect(small.length).toBeGreaterThanOrEqual(MIN_ARC);
    expect(small.start).toBeCloseTo(large.length + ARC_GAP);
    expect(small.start + small.length + ARC_GAP).toBeCloseTo(100);
  });
});

describe("dotsOf", () => {
  it("leaves the ring whole without anything out of it", () => {
    expect(dotsOf(0)).toEqual({ start: 100, dots: [] });
  });

  it("has at least two dots, fainter one after the other, at its end", () => {
    const { start, dots } = dotsOf(1);
    expect(start).toBe(85);
    expect(dots).toEqual([
      { at: 88.75, opacity: 1 },
      { at: 96.25, opacity: 0.35 },
    ]);
  });

  it("goes all around when there's nothing else", () => {
    const { start, dots } = dotsOf(100);
    expect(start).toBe(0);
    expect(dots).toHaveLength(13);
  });
});

describe("stripesOf", () => {
  const sumOf = (stripes: string) =>
    stripes.split(" ").reduce((sum, it) => sum + Number(it), 0);

  it("goes from one end of the arc to the other, once around", () => {
    for (const length of [6, 24, 63.5, 100]) {
      const stripes = stripesOf(length).split(" ").map(Number);
      expect(stripes.length % 2).toBe(0);
      expect(stripes.at(-1)).toBeCloseTo(100 - length, 1);
      expect(sumOf(stripesOf(length))).toBeCloseTo(100, 0);
    }
  });

  it("has two thin ones in an arc without room", () => {
    expect(stripesOf(5)).toBe("1.80 1.40 1.80 95.00");
  });
});
