import type { UUID } from "node:crypto";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type { RecapTickets } from "../model/types";

/** All about the active workspace. */
type RecapCommands = {
  /** None without a sprint. */
  list_recap_tickets: {
    args: { sprintId: UUID | null };
    returns: RecapTickets;
  };
};

export const invokeRecap = createInvoker<RecapCommands>("recap command");
