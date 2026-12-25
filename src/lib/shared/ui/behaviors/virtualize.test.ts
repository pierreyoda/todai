import { describe, expect, it } from "vitest";

import { visibleRange } from "./virtualize.svelte";

describe("visibleRange", () => {
  const list = { height: 100, itemHeight: 20, count: 50, overscan: 2 };

  it("starts at the first item", () => {
    expect(visibleRange({ ...list, offset: 0 })).toEqual({
      start: 0,
      end: 7,
      before: 0,
      after: 860,
    });
  });

  it("keeps the height of the whole list", () => {
    const { start, end, before, after } = visibleRange({
      ...list,
      offset: 410,
    });
    expect([start, end]).toEqual([18, 28]);
    expect(before + (end - start) * 20 + after).toBe(1000);
  });

  it("ends at the last item", () => {
    expect(visibleRange({ ...list, offset: 900 })).toMatchObject({
      end: 50,
      after: 0,
    });
    expect(visibleRange({ ...list, count: 0, offset: 0 }).end).toBe(0);
  });
});
