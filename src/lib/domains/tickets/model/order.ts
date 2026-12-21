import type { Placement } from "./types";

/**
 * `items` with the one `id` moved right before or after `targetId`, as `reorder_ticket` does with the tickets of a
 * view: e.g. to show it right away. In the same order if either isn't in `items`, or if they're the same.
 */
export const reorderTickets = <T extends { id: string }>(
  items: readonly T[],
  id: T["id"],
  targetId: T["id"],
  placement: Placement,
): T[] => {
  const moved = items.find((item) => item.id === id);
  const others = items.filter((item) => item.id !== id);
  const targetIndex = others.findIndex((item) => item.id === targetId);
  if (!moved || targetIndex === -1) return [...items];
  others.splice(
    placement === "before" ? targetIndex : targetIndex + 1,
    0,
    moved,
  );
  return others;
};

/**
 * How `reorder_ticket` moves `ticket` first or last among the tickets as completed as it, which are listed and reordered apart:
 * next to which one of `tickets` (a view's, in display order), and on which side. `undefined` if it's already there, or
 * isn't among them.
 */
export const reorderToEdge = <T extends { id: string; completed: boolean }>(
  tickets: readonly T[],
  ticket: T,
  edge: "first" | "last",
): { targetId: T["id"]; placement: Placement } | undefined => {
  const group = tickets.filter(
    ({ completed }) => completed === ticket.completed,
  );
  if (!group.some(({ id }) => id === ticket.id)) return undefined;
  const target = edge === "first" ? group.at(0) : group.at(-1);
  if (!target || target.id === ticket.id) return undefined;
  return {
    targetId: target.id,
    placement: edge === "first" ? "before" : "after",
  };
};

/** Whether `a` and `b` list the same items in the same order. */
export const sameOrder = <T extends { id: string }>(
  a: readonly T[],
  b: readonly T[],
) => a.length === b.length && a.every((item, index) => item.id === b[index].id);
