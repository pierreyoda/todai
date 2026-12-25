export type DropPlacement = "before" | "after";

/** `items` with the one `id` moved right before or after `targetId`: in the same order if there is nothing to move. */
export const moveNextTo = <Item extends { id: string }>(
  items: readonly Item[],
  id: string,
  targetId: string,
  placement: DropPlacement,
): Item[] => {
  const moved = items.find((item) => item.id === id);
  const others = items.filter((item) => item.id !== id);
  const target = others.findIndex((item) => item.id === targetId);
  if (!moved || target < 0) return [...items];
  return others.toSpliced(
    placement === "before" ? target : target + 1,
    0,
    moved,
  );
};

/** Where the item `id` goes, moved by one place or to an end: null if it's already there. */
export const stepOf = (
  items: readonly { id: string }[],
  id: string,
  to: "previous" | "next" | "first" | "last",
): { targetId: string; placement: DropPlacement } | null => {
  const index = items.findIndex((item) => item.id === id);
  const target = {
    previous: index - 1,
    next: index + 1,
    first: 0,
    last: items.length - 1,
  }[to];
  if (index < 0 || target === index || !items[target]) return null;
  return {
    targetId: items[target].id,
    placement: target < index ? "before" : "after",
  };
};

/**
 * The place (from 1) that an item takes once dropped next to the one at `target`, and among how many. `source` is where it
 * was: null if it comes from another list.
 */
export const placeAfterDrop = ({
  source,
  target,
  placement,
  count,
}: {
  source: number | null;
  target: number;
  placement: DropPlacement;
  count: number;
}): { place: number; total: number } => {
  const place = target + (placement === "after" ? 2 : 1);
  if (source === null) return { place, total: count + 1 };
  if (source === target) return { place: source + 1, total: count };
  return { place: source < target ? place - 1 : place, total: count };
};
