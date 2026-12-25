import { createContext } from "svelte";

/** The number of columns of a `Timeline`, for its bars and its markers. */
export const [getTimeline, setTimeline] = createContext<{
  readonly count: number;
}>();

/** Where something from `start` to `end` is among `count` columns, in percentages: null out of them. */
export const extentOf = (
  { start, end }: { start: number; end: number },
  count: number,
): { left: number; width: number } | null => {
  const from = Math.max(0, start);
  const to = Math.min(count, end);
  if (count <= 0 || from >= to) return null;
  return { left: (from / count) * 100, width: ((to - from) / count) * 100 };
};
