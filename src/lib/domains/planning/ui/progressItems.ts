import type { ChartItem } from "#shared/ui/organisms/charts/types.ts";
import type { Progress, ProgressState } from "../model/types";
import { progressParts } from "../model/weights";

const LABELS: Record<ProgressState, string> = {
  completed: "completed",
  almostDone: "almost done",
  started: "in progress",
  left: "to do",
};

/**
 * The parts of `progress` in a chart: as large as they weigh, but told as numbers of tickets. In the same colors as in
 * its bar: the less of `color`, the further from completed.
 */
export const progressItems = (progress: Progress, color: string): ChartItem[] =>
  progressParts(progress).map(({ state, count, weight }) => ({
    key: state,
    label: LABELS[state],
    value: count,
    size: weight,
    color: {
      completed: color,
      almostDone: `color-mix(in oklab, ${color} 55%, transparent)`,
      started: color,
      left: "rgb(255 255 255 / 10%)",
    }[state],
    fill: state === "started" ? "striped" : "plain",
  }));
