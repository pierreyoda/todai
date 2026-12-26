import type { ProgressPart } from "#shared/ui/atoms/progress.ts";
import type { ChartItem } from "#shared/ui/organisms/charts/types.ts";
import type { Progress, ProgressState } from "../model/types";
import {
  cancelledPercent,
  completedPercent,
  type LitShares,
  progressParts,
} from "../model/weights";

/** How far a ticket is, in words: after their number. */
export const PROGRESS_LABELS: Record<ProgressState, string> = {
  completed: "completed",
  almostDone: "almost done",
  started: "in progress",
  left: "to do",
  cancelled: "cancelled",
};

/** Of no chantier: they're not part of its progress anymore. */
export const CANCELLED_COLOR = "var(--color-content-muted)";

/**
 * The parts of `progress` in a chart: as large as they weigh, but told as numbers of tickets. In the same colors as in
 * its bar: the less of `color`, the further from completed. The cancelled ones are only there if there are some. Only what
 * `lit` tells of each part stays bright, if set.
 */
export const progressItems = (
  progress: Progress,
  color: string,
  lit?: LitShares,
): ChartItem[] =>
  progressParts(progress)
    .filter(({ state, count }) => state !== "cancelled" || count > 0)
    .map(({ state, count, weight }) => ({
      key: state,
      label: PROGRESS_LABELS[state],
      value: count,
      size: weight,
      color: {
        completed: color,
        almostDone: `color-mix(in oklab, ${color} 55%, transparent)`,
        started: color,
        left: "var(--color-fill-strong)",
        cancelled: CANCELLED_COLOR,
      }[state],
      fill: CHART_FILLS[state] ?? "plain",
      lit: lit?.[state],
    }));

const CHART_FILLS: Partial<Record<ProgressState, ChartItem["fill"]>> = {
  started: "striped",
  cancelled: "dotted",
};

/** On the bar, which already has it: lighter, then. */
const LEFT_COLOR = "var(--color-fill-strong)";

/** How the tickets as far as each other look in a bar. Those left are what the others leave of it. */
export const PROGRESS_FILLS = {
  completed: "solid",
  almostDone: "soft",
  started: "striped",
  cancelled: "dotted",
} as const satisfies Partial<Record<ProgressState, ProgressPart["fill"]>>;

/** The props of a `ProgressBar` for the cancelled tickets of `progress`, after it: nothing without any. */
export const cancelledAside = (
  progress: Progress,
  lit?: LitShares,
): { max: number; aside?: ProgressPart } => {
  const parts = progressParts(progress);
  const cancelled = parts.find(({ state }) => state === "cancelled");
  if (!cancelled || cancelled.weight === 0) return { max: 100 };
  const isAlone = parts.every((it) => it === cancelled || it.weight === 0);
  return {
    max: isAlone ? 0 : 100,
    aside: {
      key: cancelled.state,
      size: cancelled.share,
      fill: PROGRESS_FILLS.cancelled,
      tone: "neutral",
      lit: lit?.cancelled,
    },
  };
};

/**
 * The props of the `ProgressBar` of `progress`, by weight: words next to it are to tell the same. Only what `lit` tells of
 * each part stays bright, if set.
 */
export const progressBar = (
  progress: Progress,
  lit?: LitShares,
): { parts: ProgressPart[]; max: number; aside?: ProgressPart } => ({
  parts: progressParts(progress).flatMap(({ state, share }): ProgressPart[] => {
    if (state === "cancelled") return [];
    if (state === "left")
      // What the others leave: only drawn to light some of it
      return lit
        ? [{ key: state, size: share, color: LEFT_COLOR, lit: lit.left }]
        : [];
    return [
      {
        key: state,
        size: share,
        fill: PROGRESS_FILLS[state],
        lit: lit?.[state],
      },
    ];
  }),
  ...cancelledAside(progress, lit),
});

/** What a small ring shows of `progress`, and the words for it: only what there is, but for those to do. */
export const progressRing = (progress: Progress) => ({
  percent: completedPercent(progress),
  /** The props of a `ProgressRing`. */
  parts: progressBar(progress).parts,
  ghost: cancelledPercent(progress),
  /** After the percentage: how many tickets are almost done, in progress and cancelled. */
  facts: progressParts(progress).flatMap(({ state, count }) =>
    state === "completed" || state === "left" || count === 0
      ? []
      : [{ label: PROGRESS_LABELS[state], count, fill: PROGRESS_FILLS[state] }],
  ),
});
