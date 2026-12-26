import {
  addDays,
  addMonths,
  type Day,
  dateToTodaiDate,
  formatWeek,
  mondayOf,
  monthOf,
} from "#core/time";
import { type Scope, sizeOf } from "./scope";
import {
  describeEstimate,
  endOf,
  estimatedUntil,
  type ProgressChart,
  type ProgressPoint,
  pointsOf,
  time,
} from "./timeline";
import type { PlanningChart } from "./types";
import { amount, formatDate, formatNumber } from "./words";

/** The most weeks that a chart shows. */
const MAX_WEEKS = 26;
/** How many of the last complete weeks tell the pace, and how many of these the fast one and the slow one. */
const PACE_WEEKS = 6;
const PACE_MEAN = 3;
/** What it takes to tell a probable end. */
const MIN_COMPLETED = 10;
const MIN_WEEKS = 4;
/** In days: a later end isn't worth telling. */
const MAX_FORECAST = 365;

/** When a chantier is likely completed: `late` is `null` if nothing tells it. */
export type Forecast = { early: Day; late: Day | null };

export type ChantierProgress = {
  /** `null` if it's too soon for one. */
  chart: ProgressChart | null;
  forecast: Forecast | null;
  /** The day that Notion tells it's due, if it's in the chart. */
  due: { at: number; label: string } | null;
  summary: string;
  /** E.g. "88 of 132 points completed". */
  total: string;
  /** What to know about it, if anything. */
  note: string | null;
  /** Which part of its scope is an estimate, if some of it is. */
  estimateNote: string | null;
};

/** The first day of each month of the axis. */
const monthTicks = (from: number, to: number): ProgressChart["ticks"] => {
  const ticks: ProgressChart["ticks"] = [];
  let at = from;
  while (at < to) {
    const day = dateToTodaiDate(new Date(at));
    const next = `${addMonths(monthOf(day), 1)}-01`;
    const until = Math.min(time(next), to);
    ticks.push({
      at,
      until,
      label: formatWeek({ start: day, end: day }).slice(0, 3),
    });
    at = until;
  }
  return ticks;
};

/** The mean of what the weeks completed, at the fast and at the slow pace. */
const pacesOf = (weeks: readonly number[]): { fast: number; slow: number } => {
  const sorted = weeks.slice(-PACE_WEEKS).sort((a, b) => b - a);
  const mean = (some: readonly number[]) =>
    some.reduce((sum, it) => sum + it, 0) / some.length;
  return {
    fast: mean(sorted.slice(0, PACE_MEAN)),
    slow: mean(sorted.slice(-PACE_MEAN)),
  };
};

/** How far a chantier is at the end of each week, with when it's likely completed. */
export const chantierProgress = (
  chart: PlanningChart,
  scope: Scope,
  dueDay: Day | null,
): ChantierProgress => {
  const { now, unit } = scope;
  const today = dateToTodaiDate(new Date(now));
  const here = scope.tickets.filter(({ isHere }) => isHere);
  const completed = here.filter((it) => it.completed !== null);
  const isDone = here.length > 0 && completed.length === here.length;
  const total = `${formatNumber(sizeOf(completed))} of ${amount(sizeOf(here), unit)} completed`;

  const firstAt = Math.min(...completed.map((it) => it.completed ?? now));
  const thisWeek = mondayOf(today);
  const firstWeek =
    completed.length > 0
      ? mondayOf(dateToTodaiDate(new Date(firstAt)))
      : thisWeek;
  const weeks: Day[] = [];
  for (let week = firstWeek; week <= thisWeek; week = addDays(week, 7))
    weeks.push(week);
  const isInWeek = (week: Day) => (it: { completed: number | null }) =>
    it.completed !== null &&
    it.completed >= time(week) &&
    it.completed < time(addDays(week, 7));
  /** Those that are over, the current one is not. */
  const complete = weeks.slice(0, -1);
  if (
    !isDone &&
    (completed.length < MIN_COMPLETED || complete.length < MIN_WEEKS)
  )
    return {
      chart: null,
      forecast: null,
      due: null,
      summary: "Not enough completed tickets yet",
      total,
      note: `Its progress shows after ${MIN_COMPLETED} completed tickets and ${MIN_WEEKS} weeks: ${completed.length} ${completed.length === 1 ? "is" : "are"} completed`,
      estimateNote: null,
    };

  // The week before the first one, for the curve to start from what was there
  const shown = [addDays(firstWeek, -7), ...weeks].slice(-MAX_WEEKS);
  const from = time(shown[0] ?? thisWeek);
  const points = pointsOf(
    scope,
    {
      at: from,
      label: `Before ${formatDate(shown[0] ?? thisWeek, today)}`,
    },
    shown.map((week) => ({
      from: time(week),
      to: time(addDays(week, 7)),
      label: `Week of ${formatDate(week, today)}`,
    })),
  );
  const last = points.at(-1) as ProgressPoint;
  const left = last.scope - last.completed;

  const { fast, slow } = pacesOf(
    complete.map((week) => sizeOf(completed.filter(isInWeek(week)))),
  );
  const endAt = (pace: number): Day | null => {
    const days = Math.ceil((left / pace) * 7);
    return days <= 10_000 ? addDays(today, days) : null;
  };
  const early = isDone || fast === 0 ? null : endAt(fast);
  const late = slow === 0 ? null : endAt(slow);
  const forecast: Forecast | null =
    early === null
      ? null
      : {
          early,
          late: late && late <= addDays(today, MAX_FORECAST) ? late : null,
        };

  const summary = isDone
    ? "All the tickets are completed"
    : forecast === null
      ? `Nothing completed in the last ${PACE_WEEKS} weeks`
      : describeForecast(forecast, today);
  const isDue = dueDay !== null && time(dueDay) >= from;
  // As far as the end that it tells, but never so far that the past is only a line
  const farthest = now + Math.max(now - from, 8 * 7 * 86_400_000);
  const ends = [forecast?.late, isDue ? dueDay : null]
    .flatMap((day) => (day ? [endOf(day)] : []))
    .filter((end) => end <= farthest);
  const to = Math.max(now, ...ends);
  const shownForecast =
    forecast?.late && endOf(forecast.late) <= to ? forecast : null;
  const unsureUntil = estimatedUntil(chart, from, last.at);
  return {
    chart: {
      unit,
      from,
      to,
      points,
      estimatedUntil: unsureUntil,
      ticks: monthTicks(from, to),
      bands: [],
      pace: [],
    },
    forecast: shownForecast,
    due:
      isDue && dueDay && endOf(dueDay) <= to
        ? { at: time(dueDay), label: `Due ${formatDate(dueDay, today)}` }
        : null,
    summary,
    total,
    estimateNote: describeEstimate(chart, unsureUntil, today),
    note: isDone
      ? null
      : forecast &&
        `From the fastest and the slowest of the last ${Math.min(complete.length, PACE_WEEKS)} weeks, if the scope stays the same`,
  };
};

const describeForecast = ({ early, late }: Forecast, today: Day): string => {
  if (!late) return `Not completed before ${formatDate(early, today)}`;
  if (early === late) return `Likely completed on ${formatDate(early, today)}`;
  return `Likely completed between ${formatDate(early, today)} and ${formatDate(late, today)}`;
};
