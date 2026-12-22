import { formatFullDay } from "#core/time";
import type { Side, TeamConflict } from "./types";

const FIELDS: Record<string, string> = {
  sprintId: "Sprint",
  chantierId: "Chantier",
  startDay: "First day",
  endDay: "Last day",
  deletedAt: "Deletion",
};

/** How to call the field in conflict, e.g. "First day" for `startDay`. */
export const fieldLabel = (field: string): string =>
  FIELDS[field] ?? field.charAt(0).toUpperCase() + field.slice(1);

/** One item, or `null` for a field without a value. */
const formatValue = (
  field: string,
  value: unknown,
  nameOf: (login: string) => string,
): string | null => {
  if (value === null || value === undefined || value === "") return null;
  if (typeof value === "boolean") return value ? "Yes" : "No";
  if (typeof value === "string") {
    if (field === "assignee") return nameOf(value);
    return field === "day" || field.endsWith("Day")
      ? formatFullDay(value as Parameters<typeof formatFullDay>[0])
      : value;
  }
  if (field === "estimate" && typeof value === "object") {
    const { unit, value: amount } = value as { unit: string; value: number };
    return `${amount} ${amount === 1 ? unit.replace(/s$/, "") : unit}`;
  }
  return JSON.stringify(value);
};

/** What keeping the value of `side` means: `null` if it leaves the field empty. */
export const describeSide = (
  conflict: Pick<TeamConflict, "field" | "local" | "team">,
  side: Side,
  nameOf: (login: string) => string,
): string | null => {
  const value = conflict[side];
  if (conflict.field === "deletedAt")
    return value === null ? "Keep it" : "Delete it";
  return formatValue(conflict.field, value, nameOf);
};
