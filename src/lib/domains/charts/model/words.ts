import { type Day, daysBetween, formatWeek } from "#core/time";
import type { Unit } from "./types";

const NUMBER = new Intl.NumberFormat("en-US", { maximumFractionDigits: 1 });

/** With a decimal at most: a ticket without a weight can count as 2.5 points. */
export const formatNumber = (value: number): string => NUMBER.format(value);

/** `value` as it's shown. */
export const rounded = (value: number): number => Math.round(value * 10) / 10;

/** E.g. "3 tickets", or "1 ticket". */
export const countOf = (count: number, word: string): string =>
  `${formatNumber(count)} ${rounded(count) === 1 ? word : `${word}s`}`;

/** E.g. "8 points", or "1 ticket". */
export const amount = (value: number, unit: Unit): string =>
  countOf(value, unit === "points" ? "point" : "ticket");

/** E.g. "+8", "−3" or "0". */
export const formatChange = (change: number): string => {
  const value = rounded(change);
  if (value === 0) return "0";
  return `${value > 0 ? "+" : "−"}${formatNumber(Math.abs(value))}`;
};

/** E.g. "Dec 14", with its year if it's more than half a year away. */
export const formatDate = (day: Day, today: Day): string => {
  const isFar = Math.abs(daysBetween(today, day)) > 182;
  return `${formatWeek({ start: day, end: day })}${isFar ? `, ${day.slice(0, 4)}` : ""}`;
};
