/** In radians, clockwise from the top. */
export type Slice = { start: number; end: number };

const FULL = 2 * Math.PI;

/** Large enough to be seen and pointed at, even for one among a thousand. */
export const MIN_ANGLE = (8 / 360) * FULL;

/**
 * The slices of a donut, one after the other, in proportion to `values`. Those that would be smaller than `minAngle` get
 * it, at the expense of the others. A value of 0 has an empty slice, where it would be.
 */
export const slicesOf = (
  values: readonly number[],
  minAngle = MIN_ANGLE,
): Slice[] => {
  const shown = values.filter((value) => value > 0).length;
  // As large for all when there's no room for more
  const min = Math.min(minAngle, FULL / Math.max(shown, 1));

  // Enlarging some leaves less to the others, which may then be too small in turn
  const small = new Set<number>();
  let angle = 0;
  let total = 0;
  let before: number;
  do {
    before = small.size;
    angle = FULL - small.size * min;
    total = values.reduce(
      (sum, value, i) => (small.has(i) ? sum : sum + value),
      0,
    );
    for (const [i, value] of values.entries()) {
      if (value > 0 && (value / total) * angle < min) small.add(i);
    }
  } while (small.size > before);

  let end = 0;
  return values.map((value, i) => {
    const start = end;
    if (value > 0) end += small.has(i) ? min : (value / total) * angle;
    return { start, end };
  });
};
