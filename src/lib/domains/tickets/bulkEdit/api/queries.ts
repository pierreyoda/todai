import type { UUID } from "node:crypto";
import { queryOptions } from "@tanstack/svelte-query";
import { ticketKeys } from "../../api/queries";
import { invokeBulkEdit } from "./commands";

/** What a bulk edit changes, as set by the user. */
export const bulkEditQueryOptions = queryOptions({
  queryKey: ticketKeys.bulkEdit(),
  queryFn: () => invokeBulkEdit({ name: "get_bulk_edit" }),
});

/** How the tickets are related to the sprints in Notion: `null` if their sprint can't be changed. */
export const sprintColumnQueryOptions = queryOptions({
  queryKey: ticketKeys.sprintColumn(),
  queryFn: () => invokeBulkEdit({ name: "get_sprint_column" }),
});

/** What putting some tickets in a sprint does, or in none. Not cached: for the user to confirm it right away. */
export const previewSprintChange = (args: {
  ticketIds: UUID[];
  sprintId: UUID | null;
  isSingle: boolean;
}) => invokeBulkEdit({ name: "preview_sprint_change", args });
