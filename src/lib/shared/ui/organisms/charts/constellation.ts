import type { ProgressPart } from "../../atoms/progress";

/** Someone in a `Constellation`, around the groups. */
export type ConstellationPerson = {
  key: string;
  name: string;
  /** Under them, e.g. their first name. */
  label: string;
  /** For screen readers: their name, and what `value` counts. */
  title: string;
  /** Any CSS color. */
  color: string;
  /** The more, the larger they are. */
  value: number;
  /** What a full ring and the mark tell apart: e.g. an account elsewhere. */
  linked: boolean;
};

/** What people have in common, in the middle of a `Constellation`. */
export type ConstellationGroup = {
  key: string;
  label: string;
  /** For screen readers: its label, and what's in it. */
  title: string;
  /** How far it is, in percents, as in a `ProgressRing`: `undefined` for what stands for several ones. */
  parts?: readonly ProgressPart[];
  /** What's out of it, e.g. cancelled, in percents of all that it has. */
  ghost?: number;
  /** Its page, which a click then opens. */
  href?: string;
};

/** From a person to a group. */
export type ConstellationLine = {
  person: string;
  group: string;
  /** The more, the thicker it is. Dashed for 0. */
  value: number;
  /** How many lights go along it. */
  lights: number;
  /** How many hollow ones drift back from the group and go out: e.g. for what's cancelled. */
  ghosts?: number;
};

export type Point = { x: number; y: number };
/** The room of a drawing, and how many people are in it. */
export type Box = { width: number; height: number; people: number };

/** The room for which the sizes below are made. */
const USUAL = { width: 740, height: 400 };
/** So that many people, and their names, don't touch what they're around. */
const USUAL_CROWDED = { width: 800, height: 540 };
const MANY_PEOPLE = 8;
const SCALES = { least: 1, leastCrowded: 0.8, most: 2 };

/** How much larger everything is than its usual size: the more room there is, the larger. */
export const scaleOf = ({ width, height, people }: Box): number => {
  const isCrowded = people > MANY_PEOPLE;
  const usual = isCrowded ? USUAL_CROWDED : USUAL;
  return Math.min(
    SCALES.most,
    Math.max(
      isCrowded ? SCALES.leastCrowded : SCALES.least,
      Math.min(width / usual.width, height / usual.height),
    ),
  );
};

/** The same for the words, which are easy to read long before they're twice as large: from 11 to 16px. */
export const textScaleOf = (scale: number): number =>
  Math.max(0.9, 1 + (scale - 1) * 0.35);

/** From the smallest to the largest person, in pixels. */
const DIAMETERS = [34, 52] as const;
/** From the thinnest to the thickest line. */
const THICKNESSES = [1.5, 5] as const;
/** A few tickets never make someone the largest, even if the others have less. */
const LEAST_MAX = 6;

const between = (
  [least, most]: readonly [number, number],
  value: number,
  max: number,
): number =>
  least +
  (most - least) * Math.sqrt(Math.min(1, value / Math.max(max, LEAST_MAX)));

/** The diameter of someone with `value`, when the largest has `max`. */
export const diameterOf = (value: number, max: number): number =>
  between(DIAMETERS, value, max);

export const thicknessOf = (value: number, max: number): number =>
  between(THICKNESSES, value, max);

/** The room of someone at the edges: half of the largest one, and their name under them. */
const EDGE = { x: 52, top: 40, bottom: 56 };

const edgeOf = (box: Box): typeof EDGE => {
  const scale = scaleOf(box);
  return {
    x: EDGE.x * scale,
    top: EDGE.top * scale,
    bottom: EDGE.bottom * scale,
  };
};

/** People around the middle, evenly: from the top right, for nobody to be right above a group. */
export const placePeople = (box: Box): Point[] => {
  const { width, height, people: count } = box;
  const edge = edgeOf(box);
  const middle = { x: width / 2, y: (height + edge.top - edge.bottom) / 2 };
  const radius = {
    x: Math.max(0, middle.x - edge.x),
    y: Math.max(0, middle.y - edge.top),
  };
  return Array.from({ length: count }, (_, i) => {
    const angle = -Math.PI / 2 + 0.42 + (i * 2 * Math.PI) / count;
    return {
      x: middle.x + radius.x * Math.cos(angle),
      y: middle.y + radius.y * Math.sin(angle),
    };
  });
};

/** How many groups are in each row, by how many there are. */
const ROWS: readonly (readonly number[])[] = [
  [],
  [1],
  [2],
  [1, 2],
  [1, 2, 1],
  [2, 1, 2],
  [2, 2, 2],
  [2, 3, 2],
  [3, 2, 3],
  [3, 3, 3],
];
export const MAX_GROUPS = ROWS.length - 1;

const rowsOf = (count: number) => ROWS[Math.min(count, MAX_GROUPS)] ?? [];

/** The width of the widest label of a group, among `count` of them: two of the same row never touch. */
export const groupWidth = (count: number, box: Box): number =>
  Math.min(
    150 * scaleOf(box),
    (box.width * 0.54) / Math.max(1, ...rowsOf(count)),
  );

/** Groups in the middle, in rows that are a little shifted, as if they were there by chance. */
export const placeGroups = (count: number, box: Box): Point[] => {
  const rows = rowsOf(count);
  const scale = scaleOf(box);
  const edge = edgeOf(box);
  const stepX = groupWidth(count, box) + 14 * scale;
  const stepY = Math.min(80 * scale, box.height * 0.17);
  const middleY = (box.height + edge.top - edge.bottom) / 2;
  return rows.flatMap((inRow, row) =>
    Array.from({ length: inRow }, (_, i) => ({
      x:
        box.width / 2 +
        (i - (inRow - 1) / 2) * stepX +
        (row % 2 === 0 ? -0.06 : 0.1) * stepX,
      y:
        middleY +
        (row - (rows.length - 1) / 2) * stepY +
        (i % 2 === 0 ? -5 : 5) * scale,
    })),
  );
};

/** The control point of the curve between two points: always bent to the same side. */
export const bendOf = (from: Point, to: Point): Point => ({
  x: (from.x + to.x) / 2 + (to.y - from.y) * 0.18,
  y: (from.y + to.y) / 2 - (to.x - from.x) * 0.18,
});

/** Where `part` (from 0 to 1) of the curve is. */
export const pointOn = (
  from: Point,
  bend: Point,
  to: Point,
  part: number,
): Point => {
  const rest = 1 - part;
  const along = (axis: "x" | "y") =>
    rest * rest * from[axis] +
    2 * rest * part * bend[axis] +
    part * part * to[axis];
  return { x: along("x"), y: along("y") };
};
