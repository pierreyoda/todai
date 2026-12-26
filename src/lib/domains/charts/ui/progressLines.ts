import type {
  ChartDetails,
  ChartLine,
} from "#shared/ui/organisms/charts/types.ts";
import type { ProgressChart, ProgressPoint } from "../model/timeline";
import { formatChange, formatNumber, rounded } from "../model/words";
import type { ChartNumbers } from "./ChartCard.svelte";

type Series = {
  key: "completed" | "almostDone" | "scope";
  label: string;
  color: string;
};

/** The curves of a chart: the almost done tickets only have one if there are some. */
const seriesOf = ({ points }: ProgressChart, color: string): Series[] => [
  { key: "completed", label: "Completed", color },
  ...(points.some((it) => it.almostDone > it.completed)
    ? [
        {
          key: "almostDone",
          label: "With almost done",
          color: `color-mix(in oklab, ${color} 55%, transparent)`,
        } as const,
      ]
    : []),
  { key: "scope", label: "Scope", color: "var(--color-content)" },
];

/** From the back to the front. */
export const linesOf = (chart: ProgressChart, color: string): ChartLine[] =>
  seriesOf(chart, color)
    .map(
      ({ key, label, color }): ChartLine => ({
        key,
        label,
        color,
        values: chart.points.map((point) => point[key]),
        main: key === "completed",
        ...(key === "scope" && {
          shape: "steps",
          estimatedUntil: chart.estimatedUntil,
        }),
      }),
    )
    .reverse();

/** E.g. "112 (+8)". */
const valueOf = ({ change, ...point }: ProgressPoint, key: Series["key"]) => {
  const value = formatNumber(point[key]);
  return change && rounded(change[key]) !== 0
    ? `${value} (${formatChange(change[key])})`
    : value;
};

/** The points of the axis, with their details. */
export const pointsOf = (
  chart: ProgressChart,
  color: string,
): { at: number; details: ChartDetails }[] =>
  chart.points.map((point) => ({
    at: point.at,
    details: {
      title: point.label,
      lines: [
        ...seriesOf(chart, color).map(({ key, label, color }) => ({
          text: label,
          value: valueOf(point, key),
          color,
        })),
        ...(point.pace === null
          ? []
          : [{ text: "Even pace", value: formatNumber(point.pace) }]),
      ],
    },
  }));

/** The same as a table, whose rows are each a `step`, e.g. "Day". */
export const numbersOf = (chart: ProgressChart, step: string): ChartNumbers => {
  const series = seriesOf(chart, "");
  const hasPace = chart.points.some(({ pace }) => pace !== null);
  return {
    columns: [
      step,
      ...series.map(({ label }) => label),
      ...(hasPace ? ["Even pace"] : []),
    ],
    rows: chart.points.map((point) => ({
      key: String(point.at),
      cells: [
        point.label,
        ...series.map(({ key }) => formatNumber(point[key])),
        ...(point.pace === null ? [] : [formatNumber(point.pace)]),
      ],
    })),
  };
};
