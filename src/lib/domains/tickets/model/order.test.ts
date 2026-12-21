import { describe, expect, it } from "vitest";

import { reorderTickets, reorderToEdge, sameOrder } from "./order";

const items = ["a", "b", "c", "d"].map((id) => ({ id }));
const ids = (list: readonly { id: string }[]) =>
  list.map(({ id }) => id).join("");

describe("reorderTickets", () => {
  it.each([
    ["d", "b", "before", "adbc"],
    ["a", "c", "after", "bcad"],
    ["d", "a", "before", "dabc"],
    ["a", "d", "after", "bcda"],
    // Past its neighbor
    ["a", "b", "after", "bacd"],
    ["c", "b", "before", "acbd"],
    // Already there
    ["b", "c", "before", "abcd"],
    ["c", "b", "after", "abcd"],
  ] as const)(
    "moves %s next to %s (%s): %s",
    (id, targetId, placement, expected) => {
      expect(ids(reorderTickets(items, id, targetId, placement))).toBe(
        expected,
      );
    },
  );

  it.each([
    ["itself", "b", "b"],
    ["an unknown ticket", "x", "b"],
    ["an unknown target", "b", "x"],
  ])("keeps the order for %s", (_, id, targetId) => {
    expect(ids(reorderTickets(items, id, targetId, "after"))).toBe("abcd");
  });

  it("leaves the list it's given unchanged", () => {
    reorderTickets(items, "a", "d", "after");
    expect(ids(items)).toBe("abcd");
  });
});

describe("reorderToEdge", () => {
  // `x` and `y` are completed: in display order, among the others
  const ticket = (id: string) => ({ id, completed: id === "x" || id === "y" });
  const tickets = ["a", "x", "b", "c", "y"].map(ticket);

  it.each([
    ["c", "first", "a", "before"],
    ["b", "first", "a", "before"],
    ["a", "last", "c", "after"],
    ["b", "last", "c", "after"],
    // Among the completed ones only
    ["y", "first", "x", "before"],
    ["x", "last", "y", "after"],
  ] as const)("moves %s %s: %s (%s)", (id, edge, targetId, placement) => {
    expect(reorderToEdge(tickets, ticket(id), edge)).toEqual({
      targetId,
      placement,
    });
  });

  it.each([
    ["a", "first"],
    ["c", "last"],
    ["x", "first"],
    ["y", "last"],
  ] as const)("leaves %s already %s", (id, edge) => {
    expect(reorderToEdge(tickets, ticket(id), edge)).toBeUndefined();
  });

  it("ignores a ticket it isn't given", () => {
    expect(reorderToEdge(tickets, ticket("z"), "first")).toBeUndefined();
    expect(reorderToEdge([], ticket("a"), "last")).toBeUndefined();
  });
});

describe("sameOrder", () => {
  it("compares the items' IDs in order", () => {
    expect(sameOrder(items, [...items])).toBe(true);
    expect(sameOrder(items, reorderTickets(items, "a", "b", "after"))).toBe(
      false,
    );
    expect(sameOrder(items, items.slice(1))).toBe(false);
  });
});
