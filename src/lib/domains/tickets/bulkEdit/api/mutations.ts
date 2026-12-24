import { createMutation, useQueryClient } from "@tanstack/svelte-query";
import type { MutationHooks } from "#shared/ipc/mutations.ts";
import type { BulkEdit, TicketEdit } from "../model/types";
import { invokeBulkEdit } from "./commands";
import { bulkEditQueryOptions } from "./queries";

/** Sets what a bulk edit changes. Must be called during component initialization. */
export const createSetBulkEditMutation = (
  hooks: MutationHooks<BulkEdit, null> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (edit: BulkEdit) =>
      invokeBulkEdit({ name: "set_bulk_edit", args: { edit } }),
    onSuccess: async (_, edit) => {
      await queryClient.invalidateQueries({
        queryKey: bulkEditQueryOptions.queryKey,
      });
      hooks.onSuccess?.(null, edit);
    },
  }));
};

/** Changes a ticket in Notion. The tickets are to be refreshed afterwards, once for all those changed. */
export const changeNotionTicket = (edit: TicketEdit) =>
  invokeBulkEdit({ name: "change_notion_ticket", args: edit });
