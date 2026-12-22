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

/** A regular ticket with a link to the page of one to sync: it can become the ticket of this page. */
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

/** The tickets of a chantier in Notion, before they're synced. */
export type ReadyTickets = {
  count: number;
  finished: number;
  /** Those already in another synced chantier: they stay there. */
  elsewhere: number;
  /** Those that the user deleted once synced: they stay deleted. */
  deleted: number;
  linked: LinkedTicket[];
};

/** The tickets that went out of the synchronization. */
export type Departures = {
  /** Those that nobody used. */
  deleted: number;
  /** Those that became regular tickets. */
  kept: number;
};

/** Where the synchronization of the tickets of a chantier stands. */
export type ChantierTicketSync = {
  isOn: boolean;
  /** `null` until its tickets are read, e.g. when a teammate started it. */
  checkedAt: Date | null;
  /** Those that the user deleted: they can be restored. */
  deleted: number;
  /** Those that Notion doesn't give anymore: they keep their last values. */
  unavailable: number;
  /** The other synced chantiers where tickets of this one are. */
  elsewhere: { chantierId: UUID; name: string; count: number }[];
};

/** Why the database of the tickets can't be used. `database` is its title. */
export type SyncObstacle =
  | { kind: "missingColumns"; database: string; columns: string[] }
  | { kind: "noAccess"; database: string };

/** What a refresh of the tickets of a chantier did. */
export type TicketsRefresh = {
  /** Whether Notion answered: the tickets are worth listing again then. */
  isRead: boolean;
  /** Why it couldn't be asked, if so. */
  problem?: IntegrationProblem;
  obstacle?: SyncObstacle;
  /** The tickets that are in no synced chantier anymore. */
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
};

/** The statuses of the tickets of all the synced chantiers, in the order to sort them by. */
export type TicketStatuses = {
  /** Empty until Notion told them. */
  statuses: TicketStatus[];
  /** Whether the user arranged them: they follow Notion otherwise. */
  isArranged: boolean;
};

/** How the user arranges the statuses, by their ID. */
export type StatusArrangement = { order: string[]; hidden: string[] };

export type { NotionTickets };
