import { describe, expect, it } from "vitest";

import { moveNextTo, placeAfterDrop, stepOf } from "./reorder";

const items = ["a", "b", "c", "d"].map((id) => ({ id }));
const idsOf = (list: readonly { id: string }[]) =>
  list.map(({ id }) => id).join("");

describe("moveNextTo", () => {
  it("moves an item before or after another one", () => {
    expect(idsOf(moveNextTo(items, "a", "c", "before"))).toBe("bacd");
    expect(idsOf(moveNextTo(items, "a", "c", "after"))).toBe("bcad");
    expect(idsOf(moveNextTo(items, "d", "a", "before"))).toBe("dabc");
  });

  it("changes nothing for the same item or an unknown one", () => {
    expect(idsOf(moveNextTo(items, "b", "b", "after"))).toBe("abcd");
    expect(idsOf(moveNextTo(items, "x", "b", "after"))).toBe("abcd");
    expect(idsOf(moveNextTo(items, "b", "x", "after"))).toBe("abcd");
  });
});

describe("stepOf", () => {
  it.each([
    ["previous", "acbd"],
    ["next", "abdc"],
    ["first", "cabd"],
    ["last", "abdc"],
  ] as const)("moves an item to the %s place", (to, order) => {
    const step = stepOf(items, "c", to);
    expect(step).not.toBeNull();
    if (step)
      expect(idsOf(moveNextTo(items, "c", step.targetId, step.placement))).toBe(
        order,
      );
  });

  it("has nowhere to go from an end", () => {
    expect(stepOf(items, "a", "previous")).toBeNull();
    expect(stepOf(items, "a", "first")).toBeNull();
    expect(stepOf(items, "d", "next")).toBeNull();
    expect(stepOf(items, "d", "last")).toBeNull();
    expect(stepOf(items, "x", "first")).toBeNull();
  });
});

describe("placeAfterDrop", () => {
  it("is that of the target in the same list, in both directions", () => {
    const down = { source: 0, target: 2, count: 4 } as const;
    expect(placeAfterDrop({ ...down, placement: "after" }).place).toBe(3);
    expect(placeAfterDrop({ ...down, placement: "before" }).place).toBe(2);
    const up = { source: 3, target: 1, count: 4 } as const;
    expect(placeAfterDrop({ ...up, placement: "before" }).place).toBe(2);
    expect(placeAfterDrop({ ...up, placement: "after" }).place).toBe(3);
  });

  it("doesn't change next to itself", () => {
    expect(
      placeAfterDrop({ source: 1, target: 1, placement: "after", count: 4 }),
    ).toEqual({ place: 2, total: 4 });
  });

  it("counts one more in another list", () => {
    expect(
      placeAfterDrop({ source: null, target: 0, placement: "after", count: 2 }),
    ).toEqual({ place: 2, total: 3 });
  });
});
