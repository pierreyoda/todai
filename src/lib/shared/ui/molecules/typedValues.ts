/** What's typed in `FieldNumber`, `FieldTime` and `FieldDuration`: read, written and changed by steps. */

export type StepOptions = { min?: number; max?: number; step: number };

const decimalsOf = (value: number): number =>
  `${value}`.split(".")[1]?.length ?? 0;

/**
 * `value` moved by `by` steps, as a native number input does: to the next multiples of the step from `min`, and never
 * past the limits. Without a value, starts from the limit that's the closest to 0.
 */
export const stepValue = (
  value: number | null,
  by: number,
  { min = -Infinity, max = Infinity, step }: StepOptions,
): number => {
  if (value === null) return Math.min(Math.max(0, min), max);
  const base = Number.isFinite(min) ? min : 0;
  const decimals = Math.max(decimalsOf(step), decimalsOf(base));
  // Without the errors of the binary fractions, e.g. 0.3 / 0.1
  const steps = Number(((value - base) / step).toFixed(6));
  const last = Math.floor(Number(((max - base) / step).toFixed(6)));
  const target = by > 0 ? Math.floor(steps) + by : Math.ceil(steps) + by;
  const limited = Math.min(target, last);
  // Already past the last step, e.g. on `max`: it doesn't go back
  if (by > 0 && limited < steps) return value;
  return Math.max(min, Number((base + limited * step).toFixed(decimals)));
};

/** `null` if it isn't a number. A comma is a decimal separator too. */
export const parseNumber = (text: string): number | null => {
  const normalized = text.replace(/[\s\u202f]/g, "").replace(",", ".");
  return /^[+-]?(?:\d+\.?\d*|\.\d+)$/.test(normalized)
    ? Number(normalized)
    : null;
};

/** The minutes since midnight of e.g. "9", "9:30", "9h30", "0930" or "9:30 pm": `null` if it isn't a time. */
export const parseTime = (text: string): number | null => {
  const match = text
    .trim()
    .toLowerCase()
    .match(
      /^(\d{1,2}?)(?:\s*[:h.]\s*(\d{2})?|(\d{2}))?\s*(?:([ap])\.?m?\.?)?$/,
    );
  if (!match) return null;
  const [, hourText, separated, joined, half] = match;
  const minutes = Number(separated ?? joined ?? 0);
  let hours = Number(hourText);
  if (half) {
    if (hours < 1 || hours > 12) return null;
    hours = (hours % 12) + (half === "p" ? 12 : 0);
  }
  return hours < 24 && minutes < 60 ? hours * 60 + minutes : null;
};

/** "HH:MM". */
export const formatTime = (minutes: number): string =>
  [Math.floor(minutes / 60), minutes % 60]
    .map((part) => `${part}`.padStart(2, "0"))
    .join(":");

export type DurationUnit = "d" | "h" | "min";

export type DurationOptions = {
  /** From the largest to the smallest. */
  units: readonly DurationUnit[];
  /** Those of a day of work, or of a whole day. */
  hoursPerDay: number;
};

const UNIT_NAMES: Readonly<Record<string, DurationUnit>> = {
  d: "d",
  day: "d",
  days: "d",
  h: "h",
  hr: "h",
  hrs: "h",
  hour: "h",
  hours: "h",
  m: "min",
  min: "min",
  mins: "min",
  minute: "min",
  minutes: "min",
};

const minutesIn = (unit: DurationUnit, hoursPerDay: number): number =>
  ({ d: hoursPerDay * 60, h: 60, min: 1 })[unit];

/**
 * The minutes of e.g. "1h30", "1h 30min", "1:30", "1.5 h" or "2 days": `null` if it isn't a duration. A number alone is
 * in the smallest of the units.
 */
export const parseDuration = (
  text: string,
  { units, hoursPerDay }: DurationOptions,
): number | null => {
  const normalized = text
    .trim()
    .toLowerCase()
    .replace(/(\d),(\d)/g, "$1.$2")
    .replace(/^(\d+):(\d{2})$/, "$1h$2min");
  if (!/^(?:\d+(?:\.\d+)?\s*[a-z]*\s*)+$/.test(normalized)) return null;
  let total = 0;
  let previous: DurationUnit | undefined;
  for (const [, amount, name] of normalized.matchAll(
    /(\d+(?:\.\d+)?)\s*([a-z]*)/g,
  )) {
    // After hours come minutes, after days come hours
    const following = previous === "d" ? "h" : "min";
    const unit = name
      ? UNIT_NAMES[name]
      : previous
        ? following
        : units[units.length - 1];
    if (!unit) return null;
    total += Number(amount) * minutesIn(unit, hoursPerDay);
    previous = unit;
  }
  return Math.round(total);
};

/** E.g. "1h 30min". The smallest of the units takes what's left, e.g. "1.5h" without minutes. */
export const formatDuration = (
  minutes: number,
  { units, hoursPerDay }: DurationOptions,
): string => {
  let left = minutes;
  const parts = units.flatMap((unit, i) => {
    const size = minutesIn(unit, hoursPerDay);
    const isLast = i === units.length - 1;
    const amount = isLast
      ? Number((left / size).toFixed(2))
      : Math.floor(left / size);
    left -= amount * size;
    return amount ? [`${amount}${unit}`] : [];
  });
  return parts.join(" ") || `0${units[units.length - 1]}`;
};
