import { describe, expect, it } from "vitest";

import { shareEqual } from "./shareEqual";

const ticket = (id: string, title = "Ticket", updatedAt = 0) => ({
  id,
  title,
  tagIds: ["a", "b"],
  completedAt: null,
  updatedAt: new Date(updatedAt),
  links: [{ id: `${id}-link`, createdAt: new Date(1) }],
});

describe("shareEqual", () => {
  it("keeps the previous value if it's equal, with its dates", () => {
    const previous = [ticket("1"), ticket("2")];
    expect(shareEqual(previous, [ticket("1"), ticket("2")])).toBe(previous);
  });

  it("only replaces what changed", () => {
    const previous = [ticket("1"), ticket("2")];
    const next = [ticket("1"), ticket("2", "Renamed", 5)];
    const shared = shareEqual(previous, next) as typeof next;
    expect(shared).toEqual(next);
    expect(shared).not.toBe(previous);
    expect(shared[0]).toBe(previous[0]);
    expect(shared[1]).not.toBe(previous[1]);
    expect(shared[1]?.links).toBe(previous[1]?.links);
  });

  it("finds the items of a list by their ID, once others are added, removed or moved", () => {
    const [first, second, third] = [ticket("1"), ticket("2"), ticket("3")];
    const next = [ticket("3"), ticket("4"), ticket("2")];
    const shared = shareEqual([first, second, third], next) as typeof next;
    expect(shared).toEqual(next);
    expect(shared[0]).toBe(third);
    expect(shared[2]).toBe(second);
  });

  it("tells apart lists of other lengths, and dates", () => {
    const previous = [ticket("1"), ticket("2")];
    expect(shareEqual(previous, [ticket("1")])).toEqual([ticket("1")]);
    expect(shareEqual(previous.slice(0, 1), previous)).toEqual(previous);
    const later = { at: new Date(2) };
    expect(shareEqual({ at: new Date(1) }, later)).toEqual(later);
  });

  it("tells apart a missing key and an undefined one", () => {
    const next = { b: undefined };
    const shared = shareEqual({ a: undefined }, next);
    expect(Object.keys(shared as object)).toEqual(["b"]);
  });

  it("doesn't look into other objects, nor mix kinds", () => {
    const next = new Map([["a", 1]]);
    expect(shareEqual(new Map([["a", 1]]), next)).toBe(next);
    expect(shareEqual([], {})).toEqual({});
    expect(shareEqual(null, [1])).toEqual([1]);
    expect(shareEqual(undefined, null)).toBeNull();
  });
});
