import type { UUID } from "node:crypto";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type {
  Chantier,
  ChantierFields,
  Sprint,
  SprintFields,
} from "../model/types";

type PlanningCommands = {
  /** The soonest first. */
  list_sprints: { returns: Sprint[] };
  /** Returns its ID. Refused if its name is blank, or if it ends before it starts. */
  create_sprint: { args: { sprint: SprintFields }; returns: UUID };
  /** Replaces its fields, with the same rules. */
  update_sprint: { args: { id: UUID; sprint: SprintFields }; returns: null };
  /** Its tickets stay, without a sprint. */
  delete_sprint: { args: { id: UUID }; returns: null };
  /** By name. */
  list_chantiers: { returns: Chantier[] };
  /** Returns its ID. Refused if its name is blank. */
  create_chantier: { args: { chantier: ChantierFields }; returns: UUID };
  /** Replaces its fields, with the same rule. */
  update_chantier: {
    args: { id: UUID; chantier: ChantierFields };
    returns: null;
  };
  /** Completes it, or reopens it: its tickets stay as they are. */
  toggle_chantier: { args: { id: UUID; completed: boolean }; returns: null };
  /** Its tickets stay, without a chantier. */
  delete_chantier: { args: { id: UUID }; returns: null };
};

export const invokePlanning =
  createInvoker<PlanningCommands>("planning command");
