import type { NotionName } from "#domains/planning";
import type { TicketStatuses } from "./types";

/** Where the charts read when a ticket is completed. */
export type CompletionDates = {
  /** The columns of the finished statuses, each once. */
  columns: NotionName[];
  /** The finished statuses without one: the last edit in Notion is used. */
  without: NotionName[];
  /** Those whose picked column isn't in the database anymore. */
  missing: NotionName[];
};

export const completionDates = ({
  statuses,
  dateColumns,
}: TicketStatuses): CompletionDates => {
  // The cancelled ones don't complete anything
  const finished = statuses.filter((it) => it.isFinished && !it.isCancelled);
  return {
    columns: dateColumns.filter(({ id }) =>
      finished.some(({ dateColumnId }) => dateColumnId === id),
    ),
    without: finished.filter(
      (it) => it.dateColumnId === null && !it.isDateColumnMissing,
    ),
    missing: finished.filter((it) => it.isDateColumnMissing),
  };
};
