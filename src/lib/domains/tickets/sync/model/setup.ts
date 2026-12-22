import type { NotionName } from "#domains/planning";
import type { NotionTickets, TicketColumns } from "./types";

/** The columns picked of the database of the tickets, and its finished statuses, by ID. */
export type PickedTicketColumns = TicketColumns["suggested"] & {
  finishedIds: readonly string[];
};

/** The statuses to pick first as finished with the column `statusId`. */
export const suggestedFinished = (
  columns: TicketColumns,
  statusId: string | null,
): string[] =>
  columns.status.find(({ id }) => id === statusId)?.suggestedFinished ?? [];

/**
 * The setup of the database `dataSourceId` as picked: `null` without the relation to the chantiers, a status column or a
 * finished status, which it needs.
 */
export const pickedTickets = (
  dataSourceId: string,
  columns: TicketColumns,
  picked: PickedTicketColumns,
): NotionTickets | null => {
  const find = (all: readonly NotionName[], id: string | null) => {
    const found = all.find((column) => column.id === id);
    return found ? { id: found.id, name: found.name } : null;
  };
  const chantierColumn = find(columns.chantier, picked.chantier);
  const status = columns.status.find(({ id }) => id === picked.status);
  const finishedOptions = (status?.options ?? [])
    .filter(({ id }) => picked.finishedIds.includes(id))
    .map(({ id, name }) => ({ id, name }));
  if (!chantierColumn || !status || finishedOptions.length === 0) return null;
  return {
    dataSourceId,
    title: columns.title,
    chantierColumn,
    statusColumn: { id: status.id, name: status.name },
    peopleColumn: find(columns.people, picked.people),
    weightColumn: find(columns.weight, picked.weight),
    pullRequestColumn: find(columns.pullRequests, picked.pullRequests),
    finishedOptions,
  };
};
