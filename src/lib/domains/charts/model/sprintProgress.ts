import {
  addDays,
  type Day,
  dateToTodaiDate,
  formatDay,
  isWeekend,
} from "#core/time";
import { type Scope, sizeOf, totalsAt } from "./scope";
import {
  describeEstimate,
  endOf,
  estimatedUntil,
  type ProgressChart,
  type ProgressPoint,
  pointsOf,
  time,
} from "./timeline";
import type { PlanningChart, Unit } from "./types";
import { amount, formatDate, formatNumber, rounded } from "./words";

/** The days from `first` to `last`, included. */
const daysOf = (first: Day, last: Day): Day[] => {
  const days: Day[] = [];
  for (let day = first; day <= last; day = addDays(day, 1)) days.push(day);
  return days;
};

/** What an even pace completes by `at`, between the ends that `pace` gives. */
const paceAt = (pace: ProgressChart["pace"], at: number): number | null => {
  const next = pace.findIndex((it) => it.at >= at);
  const end = pace[next];
  const start = pace[next - 1];
  if (!end) return pace.at(-1)?.value ?? null;
  if (!start) return end.value;
  const share = (at - start.at) / (end.at - start.at);
  return start.value + share * (end.value - start.value);
};

/** From 0 to `scope`, over the days of work of `days`, or over all of them if there's none. */
const evenPace = (days: readonly Day[], scope: number) => {
  const works = days.filter((day) => !isWeekend(day));
  const counted = new Set(works.length > 0 ? works : days);
  let count = 0;
  const first = days[0];
  return first === undefined
    ? []
    : [
        { at: time(first), value: 0 },
        ...days.map((day) => {
          if (counted.has(day)) count += 1;
          return { at: endOf(day), value: (scope * count) / counted.size };
        }),
      ];
};

export type SprintProgress = {
  state: "future" | "current" | "ended";
  chart: ProgressChart;
  /** What it tells, in a sentence. */
  summary: string;
  /** What changed in its scope, if anything did. */
  scopeNote: string | null;
  /** Which part of its scope is an estimate, if some of it is. */
  estimateNote: string | null;
};

/** "1 point behind an even pace" for instance. */
const describePace = (difference: number, unit: Unit): string => {
  if (Math.abs(difference) < 1) return "on an even pace";
  const size = amount(Math.abs(difference), unit);
  return `${size} ${difference > 0 ? "ahead of" : "behind"} an even pace`;
};

/** How far a sprint is on each of its days, `startDay` and `endDay` included. */
export const sprintProgress = (
  chart: PlanningChart,
  scope: Scope,
  { startDay, endDay }: { startDay: Day; endDay: Day },
): SprintProgress => {
  const { now, unit } = scope;
  const days = daysOf(startDay, endDay);
  const from = time(startDay);
  const to = endOf(endDay);
  const state = now < from ? "future" : now < to ? "current" : "ended";
  const points = pointsOf(
    scope,
    { at: from, label: `Before ${formatDay(startDay)}` },
    days.map((day) => ({
      from: time(day),
      to: endOf(day),
      label: formatDay(day),
    })),
  );
  const last = points.at(-1) as ProgressPoint;
  const pace = evenPace(days, last.scope);
  for (const point of points) point.pace = paceAt(pace, point.at);

  const today = dateToTodaiDate(new Date(now));
  const isEstimated = estimatedUntil(chart, from, last.at);
  const of = `${formatNumber(last.completed)} of ${amount(last.scope, unit)}`;
  const later = sizeOf(
    scope.tickets.filter(
      ({ isHere, completed }) => isHere && (completed ?? 0) >= to,
    ),
  );
  const summary = {
    future: `Starts on ${formatDate(startDay, today)}, with ${amount(totalsAt(scope, now).scope, unit)}`,
    current: `${of} completed, ${describePace(last.completed - (last.pace ?? 0), unit)}`,
    ended: `${of} completed at its end${later > 0 ? `, and ${amount(later, unit)} after it` : ""}`,
  }[state];
  const grown = rounded(last.scope - (points[0]?.scope ?? 0));
  const about = isEstimated === null ? "" : "about ";
  return {
    state,
    chart: {
      unit,
      from,
      to,
      points: state === "future" ? [] : points,
      estimatedUntil: isEstimated,
      ticks: days.map((day) => ({
        at: time(day),
        until: endOf(day),
        label: formatDay(day),
        short: String(Number(day.slice(8))),
      })),
      bands: weekendsOf(days),
      pace,
    },
    summary,
    estimateNote: describeEstimate(chart, isEstimated, today),
    scopeNote:
      state === "future" || grown === 0
        ? null
        : `The scope went ${grown > 0 ? "up" : "down"} by ${about}${amount(Math.abs(grown), unit)} since its start`,
  };
};

const weekendsOf = (days: readonly Day[]): ProgressChart["bands"] => {
  const bands: ProgressChart["bands"] = [];
  for (const day of days.filter(isWeekend)) {
    const last = bands.at(-1);
    if (last?.to === time(day)) last.to = endOf(day);
    else bands.push({ from: time(day), to: endOf(day) });
  }
  return bands;
};
