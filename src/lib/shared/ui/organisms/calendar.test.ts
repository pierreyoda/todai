import { describe, expect, it } from "vitest";

import { isAllowed, moveOfKey, rangeBetween } from "./calendar";

const press = (key: string, shiftKey = false) => ({ key, shiftKey });

describe("moveOfKey", () => {
  it("moves by days and weeks with the arrows", () => {
    expect(moveOfKey(press("ArrowLeft"), 3)).toEqual({ days: -1 });
    expect(moveOfKey(press("ArrowDown"), 3)).toEqual({ days: 7 });
  });

  it("goes to the ends of the week", () => {
    expect(moveOfKey(press("Home"), 2)).toEqual({ days: -2 });
    expect(moveOfKey(press("End"), 2)).toEqual({ days: 4 });
  });

  it("moves by months, and by years with Shift", () => {
    expect(moveOfKey(press("PageUp"), 0)).toEqual({ months: -1 });
    expect(moveOfKey(press("PageDown", true), 0)).toEqual({ months: 12 });
  });

  it("leaves the other keys", () => {
    expect(moveOfKey(press("Enter"), 0)).toBeNull();
  });
});

describe("isAllowed", () => {
  it("includes the limits", () => {
    const limits = { min: "2026-10-05", max: "2026-10-09" };
    expect(isAllowed("2026-10-05", limits)).toBe(true);
    expect(isAllowed("2026-10-09", limits)).toBe(true);
    expect(isAllowed("2026-10-04", limits)).toBe(false);
    expect(isAllowed("2026-10-10", limits)).toBe(false);
    expect(isAllowed("2026-10-10", {})).toBe(true);
  });
});

describe("rangeBetween", () => {
  it("starts with the first day", () => {
    const range = { start: "2026-10-05", end: "2026-10-09" };
    expect(rangeBetween("2026-10-05", "2026-10-09")).toEqual(range);
    expect(rangeBetween("2026-10-09", "2026-10-05")).toEqual(range);
  });
});
