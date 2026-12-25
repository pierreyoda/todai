import { describe, expect, it } from "vitest";
import { hiddenEdges } from "./scrollArea";

describe("hiddenEdges", () => {
  it.each([
    ["everything fits", 0, 100, 100, false, false],
    ["at the start", 0, 100, 300, false, true],
    ["in the middle", 80, 100, 300, true, true],
    ["at the end", 200, 100, 300, true, false],
    ["rounded sizes", 199.5, 100, 300, true, false],
    ["bouncing before the start", -20, 100, 300, false, true],
  ])("%s", (_, position, visible, total, start, end) => {
    expect(hiddenEdges({ position, visible, total })).toEqual({ start, end });
  });
});
