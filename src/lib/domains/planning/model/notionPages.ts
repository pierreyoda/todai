import { format } from "date-fns";
import type { NotionColor } from "#core/integrations";
import type { Day } from "#core/time";
import type {
  ChantierPage,
  NotionDatabaseSetup,
  NotionName,
} from "./notionTypes";

/** E.g. "Jan 15, 2027". */
export const formatDueDay = (day: Day): string =>
  format(new Date(`${day}T00:00`), "MMM d, yyyy");

/** What the page of a chantier tells, as shown. */
export const describeTypes = ({ types }: ChantierPage): string =>
  types.map(({ name }) => name).join(", ");

export const describeLeads = ({ leads }: ChantierPage): string =>
  leads.map(({ name }) => name ?? "Someone").join(", ");

/** What a page tells but for its title and its status, e.g. "Product · Mona · due Jan 15, 2027". */
export const pageDetails = (page: ChantierPage): string =>
  [
    describeTypes(page),
    describeLeads(page),
    page.dueDay && `due ${formatDueDay(page.dueDay)}`,
  ]
    .filter(Boolean)
    .join(" · ");

/** A value of a page, under the name of its column. */
export type PageValue = {
  label: string;
  value: string;
  /** Of a status. */
  color?: NotionColor;
  /** Of a due day in the past. */
  isLate?: boolean;
};

/** The name that `column` now has in Notion, as far as todai knows. */
export const columnLabel = (
  { lastCheck }: Pick<NotionDatabaseSetup, "lastCheck">,
  column: NotionName | null,
  otherwise: string,
): string =>
  lastCheck?.columns.find(({ id }) => id === column?.id)?.name ??
  column?.name ??
  otherwise;

/**
 * What `page` tells, with the names that its columns have in Notion: nothing for those that are empty.
 *
 * @param late Whether its chantier is.
 */
export const pageValues = (
  page: ChantierPage,
  setup: Pick<NotionDatabaseSetup, "database" | "lastCheck">,
  late: boolean,
): PageValue[] => {
  const { database } = setup;
  const labelOf = (column: NotionName | null, otherwise: string) =>
    columnLabel(setup, column, otherwise);
  const values: PageValue[] = [
    {
      label: labelOf(database.statusColumn, "Status"),
      value: page.status?.name ?? "",
      color: page.status?.color,
    },
    { label: labelOf(database.typeColumn, "Type"), value: describeTypes(page) },
    { label: labelOf(database.leadColumn, "Lead"), value: describeLeads(page) },
    {
      label: labelOf(database.dueColumn, "Due"),
      value: page.dueDay ? formatDueDay(page.dueDay) : "",
      isLate: late,
    },
    {
      label: labelOf(database.ticketCountColumn, "Tickets"),
      value: page.ticketCount?.toString() ?? "",
    },
  ];
  return values.filter(({ value }) => value !== "");
};

/** E.g. "Export, Reports and 2 others". */
export const nameSome = (pages: readonly ChantierPage[], most = 3): string => {
  const names = pages.map(({ title }) => title || "Untitled");
  const others = names.length - most;
  if (others > 1)
    return `${names.slice(0, most).join(", ")} and ${others} others`;
  const last = names.pop() ?? "";
  return names.length > 0 ? `${names.join(", ")} and ${last}` : last;
};

/** Whether `dueDay` is before `today`. */
export const isPast = (dueDay: Day | null | undefined, today: Day): boolean =>
  !!dueDay && dueDay < today;
