import { type Day, formatFullDay } from "#core/time";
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

/** How to call the item in conflict, then what of it: e.g. "Export", then "Title of the ticket". */
export const describeConflict = ({
  kind,
  name,
  field,
}: Pick<TeamConflict, "kind" | "name" | "field">): {
  name: string;
  detail: string;
} =>
  kind === "note"
    ? { name: formatFullDay(name as Day), detail: "Your note" }
    : {
        name: name || "(untitled)",
        detail: `${fieldLabel(field)} of the ${kind}`,
      };

/** Whose each value is. `author` is how the one who made the team's change is called, if they're known. */
export const sideOwners = (
  { kind }: Pick<TeamConflict, "kind">,
  author: string | null,
): Record<Side, string> =>
  kind === "note"
    ? // Only its author writes a note
      { local: "On this computer", team: "Shared from another computer" }
    : {
        local: "You",
        team: author ? `Your team, by ${author}` : "Your team",
      };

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
      ? formatFullDay(value as Day)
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
