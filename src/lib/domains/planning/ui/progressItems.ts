import type { ProgressPart } from "#shared/ui/atoms/progress.ts";
import type { ChartItem } from "#shared/ui/organisms/charts/types.ts";
import type { Progress, ProgressState } from "../model/types";
import { type LitShares, progressParts } from "../model/weights";

const LABELS: Record<ProgressState, string> = {
  completed: "completed",
  almostDone: "almost done",
  started: "in progress",
  left: "to do",
};

/**
 * The parts of `progress` in a chart: as large as they weigh, but told as numbers of tickets. In the same colors as in
 * its bar: the less of `color`, the further from completed. Only what `lit` tells of each part stays bright, if set.
 */
export const progressItems = (
  progress: Progress,
  color: string,
  lit?: LitShares,
): ChartItem[] =>
  progressParts(progress).map(({ state, count, weight }) => ({
    key: state,
    label: LABELS[state],
    value: count,
    size: weight,
    color: {
      completed: color,
      almostDone: `color-mix(in oklab, ${color} 55%, transparent)`,
      started: color,
      left: "var(--color-fill-strong)",
    }[state],
    fill: state === "started" ? "striped" : "plain",
    lit: lit?.[state],
  }));

/** On the bar, which already has it: lighter, then. */
const LEFT_COLOR = "var(--color-fill-strong)";

/** How the tickets as far as each other look in a bar. Those left are what the others leave of it. */
export const PROGRESS_FILLS = {
  completed: "solid",
  almostDone: "soft",
  started: "striped",
} as const satisfies Partial<Record<ProgressState, ProgressPart["fill"]>>;

/**
 * The props of the `ProgressBar` of `progress`, by weight: words next to it are to tell the same. Only what `lit` tells of
 * each part stays bright, if set.
 */
export const progressBar = (
  progress: Progress,
  lit?: LitShares,
): { parts: ProgressPart[]; max: number } => ({
  parts: progressParts(progress).flatMap(({ state, share }): ProgressPart[] =>
    state === "left"
      ? // What the others leave: only drawn to light some of it
        lit
        ? [{ key: state, size: share, color: LEFT_COLOR, lit: lit.left }]
        : []
      : [
          {
            key: state,
            size: share,
            fill: PROGRESS_FILLS[state],
            lit: lit?.[state],
          },
        ],
  ),
  max: 100,
});
