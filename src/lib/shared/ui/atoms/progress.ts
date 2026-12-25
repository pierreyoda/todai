import type { Tone } from "../props";

/** What some things of a `ProgressBar` have in common, e.g. completed tickets: they take `size` of its `max`. */
export type ProgressPart = {
  key: string;
  size: number;
  /** The further from the end, the lighter: whole, at half strength, or striped. In dots that fade out if it has no end. */
  fill?: ProgressFill;
  /** Those of its bar by default. */
  tone?: Tone;
  /** Chosen by the user, e.g. a chantier's. */
  color?: string | null;
  /** What stays bright of it, from its start: from 0 to 1, or else all of it. */
  lit?: number;
};

export type ProgressFill = "solid" | "soft" | "striped" | "dotted";

/**
 * One of the things of a `ProgressBar`, to light up: it takes `size` from `start`, of the `total` of the part `key`. In
 * what's left if no part has this key.
 */
export type ProgressSpot = {
  key: string;
  start: number;
  size: number;
  total: number;
};

/** In pixels. */
export type Extent = { start: number; end: number };

/** Large enough to be seen, for one among many. */
export const MIN_SPOT = 6;

/** Where `spot` is in the `extent` of its part: at least `MIN_SPOT` wide, and never out of it if there's room. */
export const spotExtent = (
  { start, end }: Extent,
  { start: from, size, total }: Omit<ProgressSpot, "key">,
): { left: number; width: number } => {
  const whole = end - start;
  const share = total > 0 ? size / total : 1;
  const middle = total > 0 ? (from + size / 2) / total : 0.5;
  const width = Math.max(share * whole, MIN_SPOT);
  const left = start + middle * whole - width / 2;
  return { left: Math.min(Math.max(left, start), end - width), width };
};

/** What `size` is of `max`, in percents, from 0 to 100. */
export const percentOf = (size: number, max: number): number =>
  max > 0 ? Math.min(Math.max((size * 100) / max, 0), 100) : 0;

/** Of a `ProgressRing`, in percents of its circle. */
export type Arc = { start: number; length: number };

/** Between two arcs, and the least that can be seen of one. */
export const ARC_GAP = 4;
export const MIN_ARC = 6;

/** Between the centers of two dots of a `ProgressRing`, in percents of its circle. */
const DOT_STEP = 7.5;
/** Fewer would look like a glitch. */
const MIN_DOTS = 2;

/** The dots of what's out of a `ProgressRing`, `ghost` percents of its circle: at its end, each fainter than the last. */
export const dotsOf = (
  ghost: number,
): { start: number; dots: { at: number; opacity: number }[] } => {
  if (ghost <= 0) return { start: 100, dots: [] };
  const count = Math.max(MIN_DOTS, Math.floor(Math.min(ghost, 100) / DOT_STEP));
  const extent = Math.max(Math.min(ghost, 100), count * DOT_STEP);
  const step = extent / count;
  return {
    start: 100 - extent,
    dots: Array.from({ length: count }, (_, i) => ({
      at: 100 - extent + (i + 0.5) * step,
      opacity: 1 - (0.65 * i) / (count - 1),
    })),
  };
};

/** Of a striped arc, in percents of the circle: from a stripe to the next one, and its width. */
const STRIPE = { step: 6.5, width: 3.2 };

/** The `stroke-dasharray` of the stripes of an arc of `length`: at least two, evenly from one end to the other. */
export const stripesOf = (length: number): string => {
  // Thinner in a short one, for them not to touch
  const width = Math.min(STRIPE.width, 0.36 * length);
  const count = Math.max(2, Math.round((length - width) / STRIPE.step) + 1);
  const gap = (length - count * width) / (count - 1);
  return Array.from({ length: count }, (_, i) => [
    width,
    i < count - 1 ? gap : 100 - length,
  ])
    .flat()
    .map((it) => it.toFixed(2))
    .join(" ");
};

/** The arcs of `values`, one after the other: with a gap after each if there are several, or none if it's 0. */
export const arcsOf = (values: readonly number[], max: number): Arc[] => {
  const shown = values.filter((value) => value > 0).length;
  const total = Math.max(
    max,
    values.reduce((sum, value) => sum + Math.max(value, 0), 0),
  );
  const gap = shown > 1 ? ARC_GAP : 0;
  // What each one has for sure, then in proportion to its value
  const least = shown > 1 ? MIN_ARC + gap : 0;
  let start = 0;
  return values.map((value) => {
    if (value <= 0 || total <= 0) return { start, length: 0 };
    const whole = least + (value / total) * (100 - shown * least);
    const arc = { start, length: whole - gap };
    start += whole;
    return arc;
  });
};
