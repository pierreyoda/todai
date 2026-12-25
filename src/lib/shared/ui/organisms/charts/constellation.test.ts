import { describe, expect, it } from "vitest";
import {
  bendOf,
  diameterOf,
  groupWidth,
  MAX_GROUPS,
  placeGroups,
  placePeople,
  pointOn,
  scaleOf,
  textScaleOf,
  thicknessOf,
} from "./constellation";

const BOX = { width: 740, height: 400, people: 5 };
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

describe("scaleOf", () => {
  it("grows with the room, up to twice the usual size", () => {
    expect(scaleOf(BOX)).toBe(1);
    expect(scaleOf({ ...BOX, width: 1480 })).toBe(1);
    expect(scaleOf({ ...BOX, width: 1480, height: 600 })).toBe(1.5);
    expect(scaleOf({ ...BOX, width: 4000, height: 3000 })).toBe(2);
  });

  it("only gets under the usual size for many people", () => {
    const small = { width: 544, height: 401 };
    expect(scaleOf({ ...small, people: 8 })).toBe(1);
    expect(scaleOf({ ...small, people: 9 })).toBe(0.8);
  });
});

describe("textScaleOf", () => {
  it("grows less than the drawing, and stays readable", () => {
    expect(textScaleOf(1)).toBe(1);
    expect(textScaleOf(2)).toBeCloseTo(1.35);
    expect(textScaleOf(0.8)).toBeCloseTo(0.93);
  });
});

describe("placePeople", () => {
  it("keeps everyone and their name in the drawing", () => {
    for (const [width, height] of [
      [544, 400],
      [944, 683],
      [1664, 963],
    ] as const) {
      for (const people of counts(12)) {
        const box = { width, height, people };
        const scale = scaleOf(box);
        const places = placePeople(box);
        expect(places).toHaveLength(people);
        for (const { x, y } of places) {
          expect(x).toBeGreaterThanOrEqual(52 * scale);
          expect(x).toBeLessThanOrEqual(width - 52 * scale);
          expect(y).toBeGreaterThanOrEqual(40 * scale);
          expect(y).toBeLessThanOrEqual(height - 56 * scale);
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
