import { describe, expect, it } from "vitest";

import { nextIndex } from "./rovingFocus";

describe("nextIndex", () => {
  it("moves with the arrows of its orientation only", () => {
    const at = { index: 1, count: 3 };
    expect(nextIndex("ArrowRight", at)).toBe(2);
    expect(nextIndex("ArrowLeft", at)).toBe(0);
    expect(nextIndex("ArrowDown", at)).toBeNull();
    const vertical = { ...at, orientation: "vertical" } as const;
    expect(nextIndex("ArrowDown", vertical)).toBe(2);
    expect(nextIndex("ArrowRight", vertical)).toBeNull();
    const both = { ...at, orientation: "both" } as const;
    expect(nextIndex("ArrowUp", both)).toBe(0);
    expect(nextIndex("ArrowRight", both)).toBe(2);
  });

  it("loops, unless told not to", () => {
    expect(nextIndex("ArrowRight", { index: 2, count: 3 })).toBe(0);
    expect(nextIndex("ArrowLeft", { index: 0, count: 3 })).toBe(2);
    expect(
      nextIndex("ArrowRight", { index: 2, count: 3, loop: false }),
    ).toBeNull();
  });

  it("goes to the limits with Home and End", () => {
    expect(nextIndex("Home", { index: 2, count: 4 })).toBe(0);
    expect(nextIndex("End", { index: 2, count: 4 })).toBe(3);
  });

  it("skips the disabled items", () => {
    const isEnabled = (index: number) => index !== 0 && index !== 2;
    expect(nextIndex("ArrowRight", { index: 1, count: 4, isEnabled })).toBe(3);
    expect(nextIndex("ArrowRight", { index: 3, count: 4, isEnabled })).toBe(1);
    expect(nextIndex("Home", { index: 3, count: 4, isEnabled })).toBe(1);
  });

  it("moves by rows in a grid, without leaving it", () => {
    const at = { index: 4, count: 8, orientation: "grid", columns: 3 } as const;
    expect(nextIndex("ArrowUp", at)).toBe(1);
    expect(nextIndex("ArrowDown", at)).toBe(7);
    expect(nextIndex("ArrowRight", at)).toBe(5);
    expect(nextIndex("Home", at)).toBe(3);
    expect(nextIndex("End", at)).toBe(5);
    expect(nextIndex("Home", { ...at, ctrl: true })).toBe(0);
    expect(nextIndex("End", { ...at, ctrl: true })).toBe(7);
    expect(nextIndex("End", { ...at, index: 6 })).toBe(7);
    expect(nextIndex("ArrowDown", { ...at, index: 5 })).toBeNull();
  });

  it("ignores the other keys", () => {
    expect(nextIndex("a", { index: 0, count: 2 })).toBeNull();
  });
});
