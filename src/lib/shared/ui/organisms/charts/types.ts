/** One of the values that a chart shows, and its legend. */
export type ChartItem = {
  key: string;
  /** After its value, e.g. "completed". */
  label: string;
  value: number;
  /** What it takes of the chart, next to the others, if it's not its value: e.g. what the counted things weigh. */
  size?: number;
  /** Any CSS color. */
  color: string;
  /** Tells it apart whatever its color: plain by default. In dots that fade out for what's out of it, e.g. cancelled. */
  fill?: "plain" | "striped" | "dotted";
  /** What stays bright of it, clockwise from its start: from 0 to 1, or else all of it. */
  lit?: number;
};

/** One of what an item is made of, to light up in its chart: it takes `size` from `start`, of the `total` of the item. */
export type ChartSpot = {
  key: ChartItem["key"];
  start: number;
  size: number;
  total: number;
  /** Any CSS color, that it's a lighter version of. */
  color: string;
};

/** What a chart tells as a whole, or of its highlighted item. */
export type ChartTotal = { value: string | number; label: string };
