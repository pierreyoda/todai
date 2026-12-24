import type { ChartItem } from "#shared/ui/charts/types.ts";
import { type ProgressPart, progressParts } from "../model/progress";
import type { Progress } from "../model/types";

const LABELS: Record<ProgressPart["state"], string> = {
  completed: "completed",
  almostDone: "almost done",
  started: "in progress",
  left: "to do",
};

/** The parts of `progress` in a chart, in the same colors as in its bar: the less of `color`, the further from completed. */
export const progressItems = (progress: Progress, color: string): ChartItem[] =>
  progressParts(progress).map(({ state, count }) => ({
    key: state,
    label: LABELS[state],
    value: count,
    color: {
      completed: color,
      almostDone: `color-mix(in oklab, ${color} 55%, transparent)`,
      started: color,
      left: "rgb(255 255 255 / 10%)",
    }[state],
    fill: state === "started" ? "striped" : "plain",
  }));
