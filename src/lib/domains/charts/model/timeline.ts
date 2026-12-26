import { addDays, type Day, dateToTodaiDate, startOfDay } from "#core/time";
import { type Scope, type Totals, totalsAt, totalsBefore } from "./scope";
import type { PlanningChart, Unit } from "./types";
import { formatDate } from "./words";

/** The totals at the end of a day or of a week, or now if it isn't over. */
export type ProgressPoint = Totals & {
  /** In milliseconds. */
  at: number;
  /** E.g. "Mon 14", or "Week of Dec 14". */
  label: string;
  /** Since the previous point: `null` for the first one. */
  change: Totals | null;
  /** What an even pace would have completed by then. */
  pace: number | null;
};

export type ProgressChart = {
  unit: Unit;
  /** The bounds of its axis, in milliseconds. */
  from: number;
  to: number;
  points: ProgressPoint[];
  /** Until when its scope is an estimate, if some of it is. */
  estimatedUntil: number | null;
  /** The names of the days, or of the months, at their start. */
  ticks: { at: number; until: number; label: string; short?: string }[];
  /** The weekends. */
  bands: { from: number; to: number }[];
  /** The ends of an even pace, and of each of its bends. */
  pace: { at: number; value: number }[];
};

/** When `day` starts, in milliseconds. */
export const time = (day: Day): number => startOfDay(day).getTime();
/** When `day` ends. */
export const endOf = (day: Day): number => time(addDays(day, 1));

const difference = (after: Totals, before: Totals): Totals => ({
  scope: after.scope - before.scope,
  completed: after.completed - before.completed,
  almostDone: after.almostDone - before.almostDone,
});

/** The points at the `start`, then at the end of each of the `steps`: those after now are left out, the last one is now. */
export const pointsOf = (
  scope: Scope,
  start: { at: number; label: string },
  steps: readonly { from: number; to: number; label: string }[],
): ProgressPoint[] => {
  const first = { ...start, ...totalsBefore(scope, start.at) };
  const points: ProgressPoint[] = [{ ...first, change: null, pace: null }];
  let previous: Totals = first;
  for (const { from, to, label } of steps) {
    if (from > scope.now) break;
    const isOver = to <= scope.now;
    const totals = isOver
      ? totalsBefore(scope, to)
      : totalsAt(scope, scope.now);
    points.push({
      ...totals,
      at: isOver ? to : scope.now,
      label,
      change: difference(totals, previous),
      pace: null,
    });
    previous = totals;
  }
  return points;
};

/** Until when the scope is an estimate, from the start of the record: nothing if that was on the first day. */
export const estimatedUntil = (
  chart: PlanningChart,
  start: number,
  end: number,
): number | null => {
  const recorded = time(dateToTodaiDate(chart.recordedAt));
  return recorded > start ? Math.min(recorded, end) : null;
};

/** Tells which part of the scope isn't sure, if some of it isn't. */
export const describeEstimate = (
  { recordedAt }: PlanningChart,
  until: number | null,
  today: Day,
): string | null =>
  until === null
    ? null
    : `The scope before ${formatDate(dateToTodaiDate(recordedAt), today)} is an estimate, without the tickets that had left`;
