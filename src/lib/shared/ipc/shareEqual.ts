type PlainObject = Record<string, unknown>;

const isPlainObject = (value: unknown): value is PlainObject =>
  value !== null &&
  typeof value === "object" &&
  Object.getPrototypeOf(value) === Object.prototype;

const idOf = (value: unknown): unknown =>
  isPlainObject(value) ? value.id : undefined;

const shareArray = (previous: readonly unknown[], next: readonly unknown[]) => {
  // By ID, for those after an added or a removed one to be found too: else at the same place
  const byId = new Map(previous.map((item) => [idOf(item), item]));
  const shared = next.map((item, i) => {
    const id = idOf(item);
    return shareEqual(id === undefined ? previous[i] : byId.get(id), item);
  });
  const isSame =
    previous.length === next.length &&
    shared.every((item, i) => Object.is(item, previous[i]));
  return isSame ? previous : shared;
};

const shareObject = (previous: PlainObject, next: PlainObject) => {
  const keys = Object.keys(next);
  const shared = Object.fromEntries(
    keys.map((key) => [key, shareEqual(previous[key], next[key])]),
  );
  const isSame =
    Object.keys(previous).length === keys.length &&
    keys.every(
      (key) =>
        Object.hasOwn(previous, key) && Object.is(shared[key], previous[key]),
    );
  return isSame ? previous : shared;
};

/**
 * `next`, with each part of it that equals its former self in `previous` replaced by it: `previous` itself if they're
 * equal. As TanStack Query's own `replaceEqualDeep`, which never finds two `Date`s equal, nor what has one, and only
 * compares the items of lists at the same place.
 */
export const shareEqual = (previous: unknown, next: unknown): unknown => {
  if (Object.is(previous, next)) return previous;
  if (previous instanceof Date && next instanceof Date)
    return Object.is(previous.getTime(), next.getTime()) ? previous : next;
  if (Array.isArray(previous) && Array.isArray(next))
    return shareArray(previous, next);
  if (isPlainObject(previous) && isPlainObject(next))
    return shareObject(previous, next);
  return next;
};
