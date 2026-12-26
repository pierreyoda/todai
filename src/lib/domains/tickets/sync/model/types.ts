import type { UUID } from "node:crypto";
import type { IntegrationProblem, NotionColor } from "#core/integrations";
import type {
  NotionName,
  NotionOption,
  NotionTickets,
} from "#domains/planning";

/** What can be picked of the database of the tickets: `suggested` has the IDs of the columns to pick first. */
export type TicketColumns = {
  title: string;
  /** The relations to the chantiers. */
  chantier: NotionName[];
  status: (NotionName & {
    options: NotionOption[];
    /** The IDs of the options to pick first as finished. */
    suggestedFinished: string[];
  })[];
  people: NotionName[];
  weight: NotionName[];
  /** The relations whose pull requests can be read. */
  pullRequests: NotionName[];
  suggested: Record<
    "chantier" | "status" | "people" | "weight" | "pullRequests",
    string | null
  >;
};

export type TicketSetupChoices = {
  /** Those that the chantiers have a relation to, by the name of this relation, the best one first. */
  databases: { dataSourceId: string; name: string }[];
  /** The one that `columns` are of: `null` if there's none. */
  dataSourceId: string | null;
  columns: TicketColumns | null;
};

/**
 * A regular ticket with a link to the page of one to sync: it can become the ticket of this page. There is one for each of
 * the pages that a ticket links to.
 */
export type LinkedTicket = {
  id: UUID;
  title: string;
  completed: boolean;
  chantierId: UUID | null;
  /** Two of them can have the same one. */
  pageId: string;
  /** Empty for an untitled page. */
  pageTitle: string;
  isPageFinished: boolean;
};

/** A regular ticket that becomes the one of a page which it links to. */
export type PickedTicket = Pick<LinkedTicket, "id" | "pageId">;

/** What the tickets are synced with: they stay so while one has them. */
export type SyncScope = { kind: "chantier" | "sprint"; id: UUID };

/** What `SyncScope` is of, as shown. */
export type SyncedGroup = {
  id: UUID;
  name: string;
  /** Its page: it can't be synced without one that's available. */
  notion: { isAvailable: boolean } | null;
};

/** The tickets of a chantier or of a sprint in Notion, before they're synced. */
export type ReadyTickets = {
  count: number;
  finished: number;
  /** Those that the user has in Notion. */
  mine: number;
  /** For a chantier, those already in another synced one: they stay there. */
  elsewhere: number;
  /** Those that go from a sprint to another one. */
  moving: number;
  /** The names of the chantiers to add. */
  newChantiers: string[];
  /** Those that the user deleted once synced: they stay deleted. */
  deleted: number;
  /** For a sprint that's already synced, those that its new teams take out of the synchronization. */
  left: Departures;
  linked: LinkedTicket[];
};

/** The teams whose tickets a sprint has. */
export type SprintTeams = {
  /** The one of the tickets that tells their teams. */
  column: NotionName;
  /** `null` for all of them, with the later ones. */
  picked: { id: string; name: string }[] | null;
  /** Whether it also has the tickets that have no team. */
  withoutTeam: boolean;
};

/** The tickets of a sprint that have the same teams. */
export type TicketGroup = {
  teamIds: string[];
  /** Whether the user has them: they're synced whatever their teams. */
  isMine: boolean;
  count: number;
};

/** The teams that the tickets of a sprint have in Notion. */
export type SprintTeamChoices = {
  /** Those of the tickets that can tell their teams. */
  columns: NotionName[];
  /** The one that all the rest is of: `null` if none is suggested, or if its teams can't be read. */
  column: NotionName | null;
  /** Those of the user first. The name is empty for an untitled one. */
  teams: { id: string; name: string; isMine: boolean }[];
  groups: TicketGroup[];
  /** The IDs of the teams to pick first. */
  suggested: string[];
  suggestsWithoutTeam: boolean;
};

/** The tickets that went out of the synchronization. */
export type Departures = {
  /** Those that nobody used. */
  deleted: number;
  /** Those that became regular tickets. */
  kept: number;
};

/** What a stop does to the synced tickets. */
export type SyncStop = Departures & {
  /** Those that another synced chantier or sprint has: they stay synced. */
  synced: number;
};

/** Where the synchronization of the tickets of a chantier or of a sprint stands. */
export type TicketSync = {
  isOn: boolean;
  /** `null` until its tickets are read, e.g. when a teammate started it. */
  checkedAt: Date | null;
  /** Those that the user deleted: they can be restored. */
  deleted: number;
  /** Those that Notion doesn't give anymore: they keep their last values. */
  unavailable: number;
  /** For a sprint that ended, its tickets in Notion that are in a later one. */
  continued: number;
  /** Whether it's a sprint that ended, and whose tickets were all read since: they're only refreshed if the user asks. */
  isOver: boolean;
  /** For a sprint, those whose tickets it has: `null` for all of them. */
  teams: SprintTeams | null;
  /** For a chantier, the other synced ones where tickets of this one are. */
  elsewhere: { chantierId: UUID; name: string; count: number }[];
};

/** Why the database of the tickets can't be used. `database` is its title. */
export type SyncObstacle =
  | { kind: "missingColumns"; database: string; columns: string[] }
  /** It has no relation to the sprints anymore. */
  | { kind: "noSprints"; database: string }
  /** Its column with the teams of the sprint is gone, or they can't be read. */
  | { kind: "noTeams"; database: string; column: string }
  | { kind: "noAccess"; database: string };

/** What a refresh of the tickets of a chantier or of a sprint did. */
export type TicketsRefresh = {
  /** Whether Notion answered: the tickets are worth listing again then. */
  isRead: boolean;
  /** Why it couldn't be asked, if so. */
  problem?: IntegrationProblem;
  obstacle?: SyncObstacle;
  /** The tickets that are in no synced chantier or sprint anymore. */
  left: Departures;
};

/** A status that the tickets can have in Notion. */
export type TicketStatus = {
  /** Notion's ID, which stays the same when renamed. */
  id: string;
  name: string;
  color: NotionColor;
  /** Whether its tickets are left out when they're sorted by status. */
  isHidden: boolean;
  /** Whether it completes its tickets. */
  isFinished: boolean;
  /** Whether its tickets are told apart from those in progress. Never if it completes them, or if it's cancelled. */
  isAlmostDone: boolean;
  /** Whether its tickets are left out of the progress, even if it completes them. */
  isCancelled: boolean;
  /** The one of the date columns that tells when its tickets got it. */
  dateColumnId: string | null;
  /** Whether the user picked a column that the database doesn't have anymore. */
  isDateColumnMissing: boolean;
};

/** The statuses of the tickets of all the synced chantiers and sprints, in the order to sort them by. */
export type TicketStatuses = {
  /** Empty until Notion told them. */
  statuses: TicketStatus[];
  /** Whether the user arranged them: they follow Notion otherwise. */
  isArranged: boolean;
  /** The date columns of the database, by name. Empty until Notion told them. */
  dateColumns: NotionName[];
};

/** How the user arranges the statuses, by their ID. */
export type StatusArrangement = { order: string[]; hidden: string[] };

/** A change of the statuses. */
export type StatusesEdit = {
  /** `null` to follow Notion. */
  arrangement: StatusArrangement | null;
  /** The IDs of those that are almost done: `null` to keep them. */
  almostDone: string[] | null;
  /** The same for the cancelled ones. */
  cancelled: string[] | null;
  /** The date columns to change, by the ID of the status: `null` for none. */
  dates: Record<string, string | null> | null;
};

export type { NotionTickets };
