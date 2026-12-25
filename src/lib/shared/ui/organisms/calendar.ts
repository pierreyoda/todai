/** A day of a calendar. Ids sort as their days do, e.g. `2026-10-05`. */
export type CalendarDay = {
  id: string;
  /** What its cell shows. */
  number: number;
  /** Its full name for screen readers, e.g. "Monday, October 5, 2026". */
  label: string;
  /** Of the previous month or the next one. */
  outside?: boolean;
};

export type CalendarWeekday = {
  /** E.g. "Mo". */
  short: string;
  /** E.g. "Monday". */
  long: string;
};

export type CalendarMove = { days: number } | { months: number };

/** `start` and `end` included. */
export type DayRange = { start: string; end: string };

export type DayLimits = { min?: string; max?: string };

/** What knows the days for the components that pick one: these don't know dates, only ids and labels. */
export type CalendarSource = {
  weekdays: readonly CalendarWeekday[];
  today: () => string;
  /** The month of a day, in full weeks: null if it can't be shown. */
  monthOf: (
    id: string,
  ) => { title: string; weeks: readonly (readonly CalendarDay[])[] } | null;
  /** The day that is so far from another one: null if there is none. */
  move: (id: string, by: CalendarMove) => string | null;
  /** A day in a few words, e.g. "Mon, Oct 5, 2026". */
  format: (id: string) => string;
};

/** Where a key goes in a calendar, from a day in this `column` of the week: null if it isn't one of these. */
export const moveOfKey = (
  { key, shiftKey }: Pick<KeyboardEvent, "key" | "shiftKey">,
  column: number,
): CalendarMove | null => {
  const months = shiftKey ? 12 : 1;
  const moves: Partial<Record<string, CalendarMove>> = {
    ArrowLeft: { days: -1 },
    ArrowRight: { days: 1 },
    ArrowUp: { days: -7 },
    ArrowDown: { days: 7 },
    Home: { days: -column },
    End: { days: 6 - column },
    PageUp: { months: -months },
    PageDown: { months },
  };
  return moves[key] ?? null;
};

export const isAllowed = (id: string, { min, max }: DayLimits): boolean =>
  (min === undefined || id >= min) && (max === undefined || id <= max);

/** The range between two days, whichever is the first. */
export const rangeBetween = (a: string, b: string): DayRange =>
  a <= b ? { start: a, end: b } : { start: b, end: a };
