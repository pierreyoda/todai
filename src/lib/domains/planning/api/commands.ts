import type { UUID } from "node:crypto";
import type { Channel } from "@tauri-apps/api/core";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type {
  ChantiersRefresh,
  DatabaseColumns,
  FoundDatabases,
  NotionChantiers,
  NotionChantiersImport,
  NotionDatabase,
  NotionDatabaseSetup,
} from "../model/notionTypes";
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
  /** The one that the workspace's chantiers come from, if any. */
  get_notion_database: { returns: NotionDatabaseSetup | null };
  /** Those whose title has `text`, or the one at this address. As the next two of Notion, fails if it can't be asked. */
  find_notion_databases: { args: { text: string }; returns: FoundDatabases };
  get_notion_database_columns: {
    args: { dataSourceId: string };
    returns: DatabaseColumns;
  };
  /** Another database than the current one unlinks the chantiers from their pages. */
  set_notion_database: { args: { database: NotionDatabase }; returns: null };
  /** Unlinks the chantiers from their pages. */
  stop_notion_database: { returns: null };
  /** All the pages of the database: `onRead` is told how many were read, as it goes. */
  list_notion_chantiers: {
    args: { onRead: Channel<number> };
    returns: NotionChantiers;
  };
  /** All or none. Returns how many were imported. */
  import_notion_chantiers: {
    args: { import: NotionChantiersImport };
    returns: number;
  };
  /** Links a chantier to the page at `url`, of the workspace's database: its name and its completion come from there. */
  link_chantier: { args: { id: UUID; url: string }; returns: null };
  unlink_chantier: { args: { id: UUID }; returns: null };
  /** Asks Notion for what changed, if it's long enough ago, or for everything if `force`. */
  refresh_chantiers: { args: { force: boolean }; returns: ChantiersRefresh };
  /** Doesn't suggest these pages anymore. */
  dismiss_notion_suggestions: { args: { pageIds: string[] }; returns: null };
};

export const invokePlanning =
  createInvoker<PlanningCommands>("planning command");
