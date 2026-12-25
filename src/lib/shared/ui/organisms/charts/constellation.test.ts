import { describe, expect, it } from "vitest";
import {
  bendOf,
  diameterOf,
  groupWidth,
  MAX_GROUPS,
  placeGroups,
  placePeople,
  pointOn,
  thicknessOf,
} from "./constellation";

const BOX = { width: 740, height: 400 };
const counts = (max: number) => Array.from({ length: max }, (_, i) => i + 1);

describe("sizes", () => {
  it("grow with the value, between two limits", () => {
    expect(diameterOf(0, 0)).toBe(34);
    expect(diameterOf(100, 100)).toBe(52);
    expect(diameterOf(4, 100)).toBeLessThan(diameterOf(9, 100));
    expect(diameterOf(2, 2)).toBeLessThan(52);
    expect(thicknessOf(30, 20)).toBe(5);
  });
});

describe("placePeople", () => {
  it("keeps everyone and their name in the drawing", () => {
    for (const width of [420, 740, 1000]) {
      for (const count of counts(12)) {
        for (const { x, y } of placePeople(count, { ...BOX, width })) {
          expect(x).toBeGreaterThanOrEqual(52);
          expect(x).toBeLessThanOrEqual(width - 52);
          expect(y).toBeGreaterThanOrEqual(40);
          expect(y).toBeLessThanOrEqual(BOX.height - 56);
        }
      }
    }
  });
});

describe("placeGroups", () => {
  it("places them all, without one over another", () => {
    for (const count of counts(MAX_GROUPS)) {
      const width = groupWidth(count, BOX);
      const places = placeGroups(count, BOX);
      expect(places).toHaveLength(count);
      for (const [i, a] of places.entries()) {
        for (const b of places.slice(i + 1)) {
          const apart = Math.abs(a.x - b.x) >= width;
          expect(apart || Math.abs(a.y - b.y) >= 34).toBe(true);
        }
      }
    }
  });
});

describe("the curve", () => {
  it("goes from one end to the other", () => {
    const [from, to] = [
      { x: 10, y: 20 },
      { x: 110, y: 20 },
    ];
    const bend = bendOf(from, to);
    expect(bend).toEqual({ x: 60, y: 2 });
    expect(pointOn(from, bend, to, 0)).toEqual(from);
    expect(pointOn(from, bend, to, 1)).toEqual(to);
    expect(pointOn(from, bend, to, 0.5)).toEqual({ x: 60, y: 11 });
  });
});
