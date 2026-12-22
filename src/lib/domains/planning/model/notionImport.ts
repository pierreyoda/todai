import type {
  ChantierFilters,
  ChantierPage,
  DatabaseColumns,
  FoundDatabase,
  ImportablePage,
  NotionDatabase,
  NotionName,
  NotionOption,
} from "./notionTypes";

/** Rather than the ID of someone: the pages without a lead. */
export const NO_LEAD = "none";

/** The columns picked of a database, and its finished statuses, by ID. */
export type PickedColumns = DatabaseColumns["suggested"] & {
  finishedIds: readonly string[];
};

/** The setup of `database` as picked: `null` without a status column or a finished status, which it needs. */
export const pickedDatabase = (
  { dataSourceId }: Pick<FoundDatabase, "dataSourceId">,
  columns: DatabaseColumns,
  picked: PickedColumns,
): NotionDatabase | null => {
  const find = (all: readonly NotionName[], id: string | null) => {
    const found = all.find((column) => column.id === id);
    return found ? { id: found.id, name: found.name } : null;
  };
  const status = columns.status.find(({ id }) => id === picked.status);
  if (!status) return null;
  const finishedOptions = status.options
    .filter(({ id }) => picked.finishedIds.includes(id))
    .map(({ id, name }) => ({ id, name }));
  if (finishedOptions.length === 0) return null;
  return {
    dataSourceId,
    title: columns.title,
    statusColumn: { id: status.id, name: status.name },
    typeColumn: find(columns.type, picked.type),
    leadColumn: find(columns.lead, picked.lead),
    dueColumn: find(columns.due, picked.due),
    ticketCountColumn: find(columns.ticketCount, picked.ticketCount),
    finishedOptions,
  };
};

/** What the first import shows: the chantiers led by the user (if a column tells) that aren't finished. */
export const firstFilters = (
  database: NotionDatabase,
  statuses: readonly NotionOption[],
  userId: string,
): ChantierFilters => ({
  statusIds: statuses
    .map(({ id }) => id)
    .filter((id) => !database.finishedOptions.some((it) => it.id === id)),
  typeId: null,
  leadId: database.leadColumn ? userId : null,
});

/**
 * The filters `saved` by the last import, without what isn't in Notion anymore: nothing would match it, and it couldn't
 * be seen in the window.
 */
export const keptFilters = (
  saved: ChantierFilters,
  database: NotionDatabase,
  statuses: readonly NotionOption[],
  pages: readonly ImportablePage[],
  userId: string,
): ChantierFilters => {
  const first = firstFilters(database, statuses, userId);
  const statusIds = saved.statusIds.filter(
    (id) => id === null || statuses.some((status) => status.id === id),
  );
  const { typeId, leadId } = saved;
  const hasType = pages.some(({ page }) =>
    page.types.some(({ id }) => id === typeId),
  );
  const hasLead =
    leadId === NO_LEAD ||
    leadId === userId ||
    pages.some(({ page }) => page.leads.some(({ id }) => id === leadId));
  return {
    // None left would show them all
    statusIds:
      statusIds.length > 0 || saved.statusIds.length === 0
        ? statusIds
        : first.statusIds,
    typeId: database.typeColumn && hasType ? typeId : null,
    leadId: database.leadColumn && hasLead ? leadId : null,
  };
};

/** `text` as compared: whatever its case and its accents. */
const comparable = (text: string): string =>
  text
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLowerCase()
    .trim();

/** Whether the person `leadId` leads `page`: nobody if it's `NO_LEAD`, or whoever if `null`. */
export const isLedBy = (
  { leads }: ChantierPage,
  leadId: string | null,
): boolean =>
  leadId === null ||
  (leadId === NO_LEAD
    ? leads.length === 0
    : leads.some(({ id }) => id === leadId));

export const matchesFilters = (
  page: ChantierPage,
  { statusIds, typeId, leadId }: ChantierFilters,
): boolean =>
  (statusIds.length === 0 || statusIds.includes(page.status?.id ?? null)) &&
  (typeId === null || page.types.some(({ id }) => id === typeId)) &&
  isLedBy(page, leadId);

/** Whether the title of a page has each word of `text`, or `text` is its address. */
const matchesText = (text: string) => {
  const words = comparable(text).split(/\s+/);
  const address = words.join("").replaceAll("-", "");
  return ({ page }: ImportablePage): boolean => {
    const title = comparable(page.title);
    return (
      words.every((word) => title.includes(word)) ||
      address.includes(page.pageId)
    );
  };
};

/**
 * The pages that `text` finds: those that match all the filters, then the `others`. The first filters hide most pages,
 * and one that's looked for by its name has to be found anyway. Without `text`, there are no others.
 */
export const searchPages = (
  pages: readonly ImportablePage[],
  filters: ChantierFilters,
  text: string,
): { matching: ImportablePage[]; others: ImportablePage[] } => {
  const found = pages.filter(matchesText(text));
  const matches = ({ page }: ImportablePage) => matchesFilters(page, filters);
  return {
    matching: found.filter(matches),
    others: text.trim() ? found.filter((page) => !matches(page)) : [],
  };
};

const byName = (a: NotionName, b: NotionName) => a.name.localeCompare(b.name);

const unique = <Item extends { id: string }>(
  items: readonly Item[],
): Item[] => [...new Map(items.map((item) => [item.id, item])).values()];

/** The types that pages have, by name. */
export const typesOf = (pages: readonly ImportablePage[]): NotionName[] =>
  unique(pages.flatMap(({ page }) => page.types)).sort(byName);

/** The people who lead pages, by name, but for the user. */
export const leadsOf = (
  pages: readonly ChantierPage[],
  userId: string | undefined,
): NotionName[] =>
  unique(pages.flatMap(({ leads }) => leads))
    .filter(({ id }) => id !== userId)
    .map(({ id, name }) => ({ id, name: name ?? "Someone" }))
    .sort(byName);

/** E.g. "3 chantiers". */
export const countChantiers = (count: number): string =>
  `${count} ${count === 1 ? "chantier" : "chantiers"}`;

/** E.g. "Delivered or Abandoned". */
export const eitherOf = (options: readonly NotionName[]): string => {
  const names = options.map(({ name }) => name);
  const last = names.pop() ?? "";
  return names.length > 0 ? `${names.join(", ")} or ${last}` : last;
};
