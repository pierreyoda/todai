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
  /** How far it is: `undefined` for what stands for several ones. */
  percent?: number;
};

/** From a person to a group. */
export type ConstellationLine = {
  person: string;
  group: string;
  /** The more, the thicker it is. */
  value: number;
  /** How many lights go along it. */
  lights: number;
};

export type Point = { x: number; y: number };
type Box = { width: number; height: number };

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

/** People around the middle, evenly: from the top right, for nobody to be right above a group. */
export const placePeople = (count: number, { width, height }: Box): Point[] => {
  const middle = { x: width / 2, y: (height + EDGE.top - EDGE.bottom) / 2 };
  const radius = {
    x: Math.max(0, middle.x - EDGE.x),
    y: Math.max(0, middle.y - EDGE.top),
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
export const groupWidth = (count: number, { width }: Box): number =>
  Math.min(150, (width * 0.58) / Math.max(1, ...rowsOf(count)));

/** Groups in the middle, in rows that are a little shifted, as if they were there by chance. */
export const placeGroups = (count: number, box: Box): Point[] => {
  const rows = rowsOf(count);
  const stepX = groupWidth(count, box) + 14;
  const stepY = Math.min(62, box.height * 0.17);
  const middleY = (box.height + EDGE.top - EDGE.bottom) / 2;
  return rows.flatMap((inRow, row) =>
    Array.from({ length: inRow }, (_, i) => ({
      x:
        box.width / 2 +
        (i - (inRow - 1) / 2) * stepX +
        (row % 2 === 0 ? -0.06 : 0.1) * stepX,
      y:
        middleY +
        (row - (rows.length - 1) / 2) * stepY +
        (i % 2 === 0 ? -5 : 5),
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
