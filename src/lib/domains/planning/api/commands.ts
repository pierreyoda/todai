import type { UUID } from "node:crypto";
import type { Channel } from "@tauri-apps/api/core";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type {
  DatabaseColumns,
  FoundDatabases,
  FoundSprint,
  NotionChantiers,
  NotionChantiersImport,
  NotionDatabase,
  NotionDatabaseSetup,
  NotionRefresh,
  NotionSprints,
  SprintSetupChoices,
  SprintsRefreshReason,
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
  /** Its tickets stay, without a sprint. Refused if it comes from Notion. */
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
  /** Moves a chantier that a synced sprint added to those of the user. */
  keep_added_chantiers: { args: { ids: UUID[] }; returns: null };
  dismiss_added_chantiers: {
    args: { ids: UUID[]; dismissed: boolean };
    returns: null;
  };
  /** Asks Notion for what changed, if it's long enough ago, or for everything if `force`. */
  refresh_chantiers: { args: { force: boolean }; returns: NotionRefresh };
  /** With the columns of `dataSourceId`, else of the best one. As the next two, fails if Notion can't be asked. */
  get_sprint_setup_choices: {
    args: { dataSourceId: string | null };
    returns: SprintSetupChoices;
  };
  /** What `set_notion_sprints` would give, the soonest first. */
  preview_notion_sprints: {
    args: { setup: NotionSprints };
    returns: FoundSprint[];
  };
  /** Gets the sprints from this database, as Notion gives them now. */
  set_notion_sprints: { args: { setup: NotionSprints }; returns: null };
  /** The sprints that nobody used are deleted, and the others become the user's. */
  stop_notion_sprints: { returns: null };
  /** Makes a sprint whose page is gone the user's. */
  keep_sprint: { args: { id: UUID }; returns: null };
  /** Asks Notion for the sprints, if it's long enough ago for this reason. */
  refresh_sprints: {
    args: { reason: SprintsRefreshReason };
    returns: NotionRefresh;
  };
  /** Doesn't suggest these pages anymore. */
  dismiss_notion_suggestions: { args: { pageIds: string[] }; returns: null };
};

export const invokePlanning =
  createInvoker<PlanningCommands>("planning command");
