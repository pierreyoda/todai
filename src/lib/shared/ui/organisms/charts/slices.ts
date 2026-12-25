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

/** Where what takes `size` from `from`, of the `total` that share `slice`, is in it. At least `minAngle`, if there's room. */
export const spotIn = (
  { start, end }: Slice,
  { start: from, size, total }: { start: number; size: number; total: number },
  minAngle = MIN_ANGLE,
): Slice => {
  const whole = end - start;
  const angle = Math.max((size / total) * whole, Math.min(minAngle, whole));
  const middle = start + ((from + size / 2) / total) * whole;
  const first = Math.min(Math.max(middle - angle / 2, start), end - angle);
  return { start: first, end: first + angle };
};

/** The part of `slice` that's lit, from its start: at least `minAngle` if there's some, and if there's room. */
export const litOf = (
  { start, end }: Slice,
  lit: number,
  minAngle = MIN_ANGLE / 2,
): Slice => {
  const whole = end - start;
  const angle = lit > 0 ? Math.max(lit * whole, Math.min(minAngle, whole)) : 0;
  return { start, end: start + angle };
};

/** From the first dot of a slice to its last one. */
const DOT_OPACITIES = { first: 1, last: 0.35 };

/** The dots of `slice`, in rows of `step` between `inner` and `outer`, each row shifted from the one before. */
export const dotsIn = (
  { start, end }: Slice,
  { inner, outer, step }: { inner: number; outer: number; step: number },
): { x: number; y: number; angle: number; opacity: number }[] => {
  const rows = Math.max(1, Math.floor((outer - inner) / step));
  const middle = (inner + outer) / 2;
  const columns = Math.max(1, Math.round(((end - start) * middle) / step));
  const width = (end - start) / columns;
  return Array.from({ length: rows }, (_, row) => {
    const radius = middle + (row - (rows - 1) / 2) * step;
    // Every other row has one less, between those of its neighbors
    const isShifted = rows > 1 && row % 2 === 0 && columns > 1;
    return Array.from({ length: columns - (isShifted ? 1 : 0) }, (_, i) => {
      const angle = start + (i + (isShifted ? 1 : 0.5)) * width;
      const part = (angle - start) / (end - start);
      return {
        x: radius * Math.sin(angle),
        y: -radius * Math.cos(angle),
        angle,
        opacity:
          DOT_OPACITIES.first +
          part * (DOT_OPACITIES.last - DOT_OPACITIES.first),
      };
    });
  }).flat();
};

/** `slice`, some turns away if it's then closer to `from`: to get there without going all the way around. */
export const closestTo = (from: Slice, { start, end }: Slice): Slice => {
  const distance = (from.start + from.end - start - end) / 2;
  const turns = Math.round(distance / FULL) * FULL;
  return { start: start + turns, end: end + turns };
};
