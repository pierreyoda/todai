import type { ProgressPart } from "../../atoms/progress";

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

/** What a chart tells of what's pointed at, or of what has the focus: a title, then a line for each thing. */
export type ChartDetails = {
  title: string;
  lines: readonly {
    text: string;
    /** After its text. */
    value?: string;
    /** That of its curve, if it has one: any CSS color. */
    color?: string;
  }[];
};

/** `details` in a sentence, for screen readers. */
export const detailsText = ({ title, lines }: ChartDetails): string =>
  [
    title,
    ...lines.map(({ text, value }) =>
      value === undefined ? text : `${text} ${value}`,
    ),
  ].join(", ");

/** A curve of a `LineChart`. */
export type ChartLine = {
  key: string;
  label: string;
  /** Any CSS color. */
  color: string;
  /** For each point of the chart. */
  values: readonly number[];
  /** `steps` is for what changes at once, e.g. a total: each value is that of the whole time before it. */
  shape?: "line" | "steps";
  /** Fills what's under it, and marks its end: for the one that matters. */
  main?: boolean;
  /** Until when it's only estimated: in dots until then. */
  estimatedUntil?: number | null;
};

/** One of the dots of a `DotPlot`. */
export type ChartDot = {
  key: string;
  /** On the axis: at its end if it's more. */
  value: number;
  details: ChartDetails;
  /** `warning` is for one that needs attention, with its value next to it. */
  tone?: "neutral" | "warning";
};

export type ChartDotRow = {
  key: string;
  label: string;
  dots: readonly ChartDot[];
};

/** One of the bars of a `BarList`. */
export type ChartBar = {
  key: string;
  label: string;
  /** Under its label, e.g. what it's made from. */
  detail?: string;
  value: number;
  /** Its value, in words. In place of the bar if it's `missing`. */
  text: string;
  missing?: boolean;
  /** What it's made of, as in a `ProgressBar`: the rest is to do. */
  parts?: readonly ProgressPart[];
  /** The same in words. */
  description?: string;
  /** Any CSS color. */
  color: string;
  /** Shows its color before its label too, e.g. for a chantier. */
  swatch?: boolean;
  /** Makes its label a link. */
  href?: string;
};
