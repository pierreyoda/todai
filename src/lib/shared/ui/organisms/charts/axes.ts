/** Larger steps than 1 that are easy to count with. */
const STEPS = [1, 2, 2.5, 5, 10];

/**
 * The values to tell along an axis from 0, evenly: the last one is `max` or a little more. Whole numbers only, and about
 * `count` steps.
 */
export const axisTicks = (max: number, count = 4): number[] => {
  const least = Math.max(max, 1) / count;
  const power = 10 ** Math.floor(Math.log10(least));
  const step = Math.max(
    1,
    STEPS.map((it) => it * power).find(
      (it) => it >= least && (it < 1 || Number.isInteger(it)),
    ) ?? 10 * power,
  );
  const steps = Math.max(1, Math.ceil(max / step));
  return Array.from({ length: steps + 1 }, (_, i) => i * step);
};

/** About as wide as `text` is, in the small size, in pixels: for what an SVG or a canvas can't measure in advance. */
export const widthOf = (text: string): number => text.length * 6.8;

/** A label centered on `x`. */
type Label = { x: number; width: number };

/** Whether to show each of `labels`, from the first one: those that would touch the previous one are left out. */
export const labelsThatFit = (
  labels: readonly Label[],
  { from, to, gap = 8 }: { from: number; to: number; gap?: number },
): boolean[] => {
  let end = Number.NEGATIVE_INFINITY;
  return labels.map(({ x, width }) => {
    const start = x - width / 2;
    const fits = start >= Math.max(from, end + gap) && x + width / 2 <= to;
    if (fits) end = x + width / 2;
    return fits;
  });
};

/** Moves `places` for them to be at least `gap` apart, in the same order, between `min` and `max` if there's room. */
export const spread = (
  places: readonly number[],
  { gap, min, max }: { gap: number; min: number; max: number },
): number[] => {
  const order = places.map((_, i) => i).sort((a, b) => places[a] - places[b]);
  const moved = [...places];
  let least = min;
  for (const i of order) {
    moved[i] = Math.max(places[i], least);
    least = moved[i] + gap;
  }
  let most = max;
  for (const i of order.reverse()) {
    moved[i] = Math.min(moved[i], most);
    most = moved[i] - gap;
  }
  return moved;
};

/** The one of `places`, in order, that `x` is about: each goes from the previous one to itself. The last one after it. */
export const columnAt = (places: readonly number[], x: number): number => {
  const index = places.findIndex((place) => place >= x);
  return index < 0 ? places.length - 1 : index;
};
