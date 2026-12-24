import type { UUID } from "node:crypto";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type {
  BulkEdit,
  ChangeOutcome,
  SprintColumn,
  SprintPreview,
  TicketEdit,
} from "../model/types";

type BulkEditCommands = {
  /** Doesn't ask Notion. `null` without a database of tickets. */
  get_bulk_edit: { returns: BulkEdit | null };
  /** For this workspace only. */
  set_bulk_edit: { args: { edit: BulkEdit }; returns: null };
  /** Asks Notion, at most once an hour. `null` if the sprint of the tickets can't be changed. */
  get_sprint_column: { returns: SprintColumn | null };
  /** Doesn't ask Notion. Without the tickets that it isn't known for. */
  preview_sprint_change: {
    args: { ticketIds: UUID[]; sprintId: UUID | null; isSingle: boolean };
    returns: SprintPreview[];
  };
  /**
   * Changes a ticket in Notion, then in todai. Fails if the settings don't have this column and this option, or if the
   * sprint ended.
   */
  change_notion_ticket: { args: TicketEdit; returns: ChangeOutcome };
};

export const invokeBulkEdit = createInvoker<BulkEditCommands>("command");
