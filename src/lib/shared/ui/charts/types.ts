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
