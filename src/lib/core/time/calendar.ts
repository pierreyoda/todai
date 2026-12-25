import type { CalendarSource } from "#shared/ui/organisms/calendar.ts";
import {
  addDays,
  addMonths,
  calendarWeeksOfMonth,
  type Day,
  dateToTodaiDate,
  formatFullDay,
  formatMonth,
  formatShortDay,
  monthBounds,
  monthOf,
} from "./days";

/** The same day of the month `count` months away, or its last day if shorter (e.g. Jan 31 => Feb 28). */
const shiftMonths = (from: Day, count: number): Day => {
  const [, last] = monthBounds(addMonths(monthOf(from), count));
  const sameDay = `${last.slice(0, 8)}${from.slice(8)}`;
  return sameDay <= last ? sameDay : last;
};

/** `get()`, or null if it's out of the years 0000-9999. */
const orNull = <T>(get: () => T): T | null => {
  try {
    return get();
  } catch {
    return null;
  }
};

/** The days of the shared components that pick one: `Calendar`, `FieldDate` and `FieldDateRange`. */
export const calendar: CalendarSource = {
  weekdays: [
    { short: "Mo", long: "Monday" },
    { short: "Tu", long: "Tuesday" },
    { short: "We", long: "Wednesday" },
    { short: "Th", long: "Thursday" },
    { short: "Fr", long: "Friday" },
    { short: "Sa", long: "Saturday" },
    { short: "Su", long: "Sunday" },
  ],
  today: () => dateToTodaiDate(new Date()),
  monthOf: (day) =>
    orNull(() => {
      const month = monthOf(day);
      return {
        title: formatMonth(month),
        weeks: calendarWeeksOfMonth(month).map((week) =>
          week.map((id) => ({
            id,
            number: Number(id.slice(8)),
            label: formatFullDay(id),
            outside: monthOf(id) !== month,
          })),
        ),
      };
    }),
  move: (day, by) =>
    orNull(() =>
      "days" in by ? addDays(day, by.days) : shiftMonths(day, by.months),
    ),
  format: formatShortDay,
};
