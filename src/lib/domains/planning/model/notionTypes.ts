import type { UUID } from "node:crypto";
import type { IntegrationProblem, NotionColor } from "#core/integrations";
import type { Day } from "#core/time";

/** A column of a Notion database, or an option of one: its ID stays the same when it's renamed. */
export type NotionName = { id: string; name: string };

export type NotionOption = NotionName & { color: NotionColor };

/** The Notion database that the chantiers come from, and which of its columns tell what. Shared with the team. */
export type NotionDatabase = {
  dataSourceId: string;
  /** Empty for an untitled one. */
  title: string;
  statusColumn: NotionName;
  typeColumn: NotionName | null;
  leadColumn: NotionName | null;
  dueColumn: NotionName | null;
  ticketCountColumn: NotionName | null;
  /** The statuses of the chantiers that are complete: at least one. */
  finishedOptions: NotionName[];
};

/**
 * The Notion database that the tickets of the synced chantiers come from, and which of its columns tell what. Shared with
 * the team.
 */
export type NotionTickets = {
  dataSourceId: string;
  /** Empty for an untitled one. */
  title: string;
  /** The relation of a ticket to its chantiers. */
  chantierColumn: NotionName;
  statusColumn: NotionName;
  peopleColumn: NotionName | null;
  weightColumn: NotionName | null;
  /** The relation of a ticket to its GitHub pull requests. */
  pullRequestColumn: NotionName | null;
  /** The statuses of the tickets that are complete: at least one. */
  finishedOptions: NotionName[];
};

/** Which pages are shown. */
export type ChantierFilters = {
  /** `null` being no status. Any if empty. */
  statusIds: (string | null)[];
  /** Any if `null`. */
  typeId: string | null;
  /** The ID of someone in Notion, or `NO_LEAD`. Any if `null`. */
  leadId: string | null;
};

export type NotionDatabaseSetup = {
  database: NotionDatabase;
  /** Those of the last import, if any. */
  filters: ChantierFilters | null;
  /** Whether to suggest the new pages that match them. */
  suggests: boolean;
  /** What Notion last told of it. `null` until its pages are read. */
  lastCheck: {
    checkedAt: Date;
    /** In the order of Notion. `null` if the status column isn't there anymore. */
    statuses: NotionOption[] | null;
    /** Its picked columns that are still there, as they're now named. */
    columns: NotionName[];
  } | null;
  /** The new pages to suggest. */
  suggestions: ChantierPage[];
  /** Set once the tickets of a chantier are synced. */
  tickets: NotionTickets | null;
};

/** What asking Notion for the changes of the chantiers did. */
export type ChantiersRefresh = {
  /** Whether it answered: they're worth listing again then. */
  isRead: boolean;
  /** Why it couldn't be asked (for everything), if so. */
  problem?: IntegrationProblem;
};

export type FoundDatabase = { dataSourceId: string; title: string };
export type FoundDatabases = {
  databases: FoundDatabase[];
  /** Whether Notion gave all those it found, rather than the first ones. */
  isComplete: boolean;
};

/** What can be picked of a database: `suggested` has the IDs of the columns to pick first. */
export type DatabaseColumns = {
  title: string;
  status: (NotionName & {
    options: NotionOption[];
    /** The IDs of the options to pick first as finished. */
    suggestedFinished: string[];
  })[];
  type: NotionName[];
  lead: NotionName[];
  due: NotionName[];
  ticketCount: NotionName[];
  suggested: Record<
    "status" | "type" | "lead" | "due" | "ticketCount",
    string | null
  >;
};

/** The page of a chantier, as Notion told about it. */
export type ChantierPage = {
  pageId: string;
  /** Empty for an untitled page. */
  title: string;
  status: NotionOption | null;
  types: NotionOption[];
  /** Without a name if the token can't read who they are. */
  leads: { id: string; name: string | null }[];
  dueDay: Day | null;
  ticketCount: number | null;
  createdAt: Date;
  lastEditedAt: Date;
};

export type ImportablePage = {
  page: ChantierPage;
  /** Whether a chantier is already linked to it. */
  isImported: boolean;
  /** A chantier only in todai with the same name, that can be linked instead of creating one. */
  sameName: { id: UUID; name: string } | null;
  /** How many tickets are of it in Notion, and have no chantier. */
  matchingTickets: number;
};

export type NotionChantiers = {
  /** In the order of Notion. `null` if the status column isn't there anymore. */
  statuses: NotionOption[] | null;
  pages: ImportablePage[];
  isComplete: boolean;
};

export type NotionChantiersImport = {
  dataSourceId: string;
  picked: { page: ChantierPage; linkTo: UUID | null }[];
  /** The IDs of the pages that match the filters: not to be suggested later. */
  seen: string[];
  filters: ChantierFilters;
  suggests: boolean;
};
