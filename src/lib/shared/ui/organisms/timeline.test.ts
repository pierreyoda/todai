import { describe, expect, it } from "vitest";

import { extentOf } from "./timeline";

describe("extentOf", () => {
  it("is in percentages of the columns", () => {
    expect(extentOf({ start: 1, end: 3 }, 4)).toEqual({ left: 25, width: 50 });
  });

  it("is cut at the ends of the timeline", () => {
    expect(extentOf({ start: -2, end: 1 }, 4)).toEqual({ left: 0, width: 25 });
    expect(extentOf({ start: 3, end: 9 }, 4)).toEqual({ left: 75, width: 25 });
  });

  it("is null out of the timeline", () => {
    expect(extentOf({ start: 4, end: 6 }, 4)).toBeNull();
    expect(extentOf({ start: 0, end: 1 }, 0)).toBeNull();
  });
});
