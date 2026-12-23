import { type Day, formatFullDay } from "#core/time";
import type { Side, TeamConflict } from "./types";

const FIELDS: Record<string, string> = {
  sprintId: "Sprint",
  chantierId: "Chantier",
  notionPageId: "Notion page",
  syncTickets: "Tickets from Notion",
  teams: "Teams of its tickets",
  teamPeople: "Members with their own tickets",
  fromSprint: "Addition by a sprint",
  startDay: "First day",
  endDay: "Last day",
  deletedAt: "Deletion",
};

/** How to call the field in conflict, e.g. "First day" for `startDay`. */
export const fieldLabel = (field: string): string =>
  FIELDS[field] ?? field.charAt(0).toUpperCase() + field.slice(1);

/** What comes from the Notion database of a field: its chantiers, for the others. */
const SETUPS: Record<string, string> = {
  tickets: "tickets",
  sprints: "sprints",
};

/** How to call the item in conflict, then what of it: e.g. "Export", then "Title of the ticket". */
export const describeConflict = ({
  kind,
  name,
  field,
}: Pick<TeamConflict, "kind" | "name" | "field">): {
  name: string;
  detail: string;
} => {
  switch (kind) {
    case "note":
      return { name: formatFullDay(name as Day), detail: "Your note" };
    case "Notion database":
      // Each side can have another one: neither names it
      return {
        name: "Notion database",
        detail: `Of the team's ${SETUPS[field] ?? "chantiers"}`,
      };
    default:
      return {
        name: name || "(untitled)",
        detail: `${fieldLabel(field)} of the ${kind}`,
      };
  }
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

type NotionName = { id: string; name: string };

/** As in the files: only what tells two databases apart, or two setups of the same one. */
type NotionDatabase = {
  title: string;
  statusColumn: NotionName;
  typeColumn: NotionName | null;
  leadColumn: NotionName | null;
  dueColumn: NotionName | null;
  ticketCountColumn: NotionName | null;
  finishedOptions: NotionName[];
};

/** As `NotionDatabase`, for the tickets. */
type NotionTickets = {
  title: string;
  chantierColumn: NotionName;
  statusColumn: NotionName;
  peopleColumn: NotionName | null;
  weightColumn: NotionName | null;
  pullRequestColumn: NotionName | null;
  finishedOptions: NotionName[];
};

/** As `NotionDatabase`, for the sprints. */
type NotionSprints = {
  title: string;
  startColumn: NotionName;
  endColumn: NotionName | null;
};

/** Its title, then its columns and its finished statuses if it has some, one per line. */
const describeSetup = (
  {
    title,
    finishedOptions,
  }: Pick<NotionDatabase, "title"> &
    Partial<Pick<NotionDatabase, "finishedOptions">>,
  columns: [string, NotionName | null][],
): string => {
  const finished = finishedOptions?.map(({ name }) => name).join(", ");
  return [
    title || "(untitled)",
    ...columns.flatMap(([label, column]) =>
      column ? [`${label}: ${column.name}`] : [],
    ),
    ...(finished === undefined ? [] : [`Finished: ${finished}`]),
  ].join("\n");
};

const describeDatabase = (database: NotionDatabase): string =>
  describeSetup(database, [
    ["Status", database.statusColumn],
    ["Type", database.typeColumn],
    ["Lead", database.leadColumn],
    ["Due day", database.dueColumn],
    ["Number of tickets", database.ticketCountColumn],
  ]);

const describeTickets = (tickets: NotionTickets): string =>
  describeSetup(tickets, [
    ["Chantier", tickets.chantierColumn],
    ["Status", tickets.statusColumn],
    ["People", tickets.peopleColumn],
    ["Weight", tickets.weightColumn],
    ["Pull requests", tickets.pullRequestColumn],
  ]);

const describeSprints = (sprints: NotionSprints): string =>
  describeSetup(sprints, [
    [sprints.endColumn ? "Start" : "Days", sprints.startColumn],
    ["End", sprints.endColumn],
  ]);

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
    if (field === "notionPageId") return `notion.so/${value}`;
    return field === "day" || field.endsWith("Day")
      ? formatFullDay(value as Day)
      : value;
  }
  if (field === "estimate" && typeof value === "object") {
    const { unit, value: amount } = value as { unit: string; value: number };
    return `${amount} ${amount === 1 ? unit.replace(/s$/, "") : unit}`;
  }
  if (field === "database") return describeDatabase(value as NotionDatabase);
  if (field === "tickets") return describeTickets(value as NotionTickets);
  if (field === "sprints") return describeSprints(value as NotionSprints);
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
