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

/** The Notion database that the sprints come from, and which of its columns tell when they are. Shared with the team. */
export type NotionSprints = {
  dataSourceId: string;
  /** Empty for an untitled one. */
  title: string;
  startColumn: NotionName;
  /** `null` if the start column has both days. */
  endColumn: NotionName | null;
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
  /** Set once the user gets the sprints from Notion. */
  sprints: {
    database: NotionSprints;
    /** `null` until its pages are read as it's now set. */
    lastCheck: {
      checkedAt: Date;
      /** Whether its columns are still there: the sprints stay as they are otherwise. */
      hasColumns: boolean;
    } | null;
  } | null;
};

/** What can be picked for the sprints. */
export type SprintSetupChoices = {
  /** Those that the chantiers or their tickets are related to. Empty if none has a date. */
  databases: { dataSourceId: string; name: string }[];
  /** The one that `columns` are of. `null` if nothing tells which one has sprints. */
  dataSourceId: string | null;
  columns: SprintColumns | null;
};

export type SprintColumns = {
  title: string;
  dates: NotionName[];
  /** `null` without any date. */
  suggested: { start: NotionName; end: NotionName | null } | null;
};

/** A sprint of Notion that todai gets, or already has. */
export type FoundSprint = { name: string; startDay: Day; endDay: Day } & (
  | { change: "new" | "known" }
  /** The user's sprint `sprintName` becomes it. */
  | { change: "linked"; sprintName: string }
);

/** Why the sprints are to be refreshed: it tells how old the last check can be. */
export type SprintsRefreshReason = "asked" | "shown" | "daily";

/** What asking Notion for the changes of the chantiers, or of the sprints, did. */
export type NotionRefresh = {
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
