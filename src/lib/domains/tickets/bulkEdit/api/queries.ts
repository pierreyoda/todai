import { queryOptions } from "@tanstack/svelte-query";
import { ticketKeys } from "../../api/queries";
import { invokeBulkEdit } from "./commands";

/** What a bulk edit changes, as set by the user. */
export const bulkEditQueryOptions = queryOptions({
  queryKey: ticketKeys.bulkEdit(),
  queryFn: () => invokeBulkEdit({ name: "get_bulk_edit" }),
});
