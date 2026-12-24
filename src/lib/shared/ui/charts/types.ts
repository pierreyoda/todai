/** One of the values that a chart shows, and its legend. */
export type ChartItem = {
  key: string;
  /** After its value, e.g. "completed". */
  label: string;
  value: number;
  /** Any CSS color. */
  color: string;
  /** Tells it apart whatever its color: plain by default. */
  fill?: "plain" | "striped";
};

/** One of what the value of an item counts, to light up in its chart: the one at `index`, from 0, of `count`. */
export type ChartSpot = {
  key: ChartItem["key"];
  index: number;
  count: number;
  /** Any CSS color, that it's a lighter version of. */
  color: string;
};
