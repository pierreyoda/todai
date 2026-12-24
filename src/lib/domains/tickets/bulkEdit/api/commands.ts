import { createInvoker } from "#shared/ipc/invoke.ts";
import type { BulkEdit, OptionChange, OptionOutcome } from "../model/types";

type BulkEditCommands = {
  /** Doesn't ask Notion. `null` without a database of tickets. */
  get_bulk_edit: { returns: BulkEdit | null };
  /** For this workspace only. */
  set_bulk_edit: { args: { edit: BulkEdit }; returns: null };
  /** Changes a ticket in Notion, then in todai. Fails if the settings don't have this column and this option. */
  set_notion_option: { args: OptionChange; returns: OptionOutcome };
};

export const invokeBulkEdit = createInvoker<BulkEditCommands>("command");
