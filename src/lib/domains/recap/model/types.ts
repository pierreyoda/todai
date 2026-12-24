import type { UUID } from "node:crypto";
import type { Chantier, Progress } from "#domains/planning";

/** Someone who has tickets in Notion, for the user to pick. */
export type TicketPerson = {
  /** Notion's, as for everyone here. */
  id: string;
  name: string;
  isMe: boolean;
  /** How many tickets they have in the sprint that was asked. */
  tickets: number;
};

/** Someone that the user picked: a column of Team Recap. */
export type RecapPerson = {
  id: string;
  name: string;
  isMe: boolean;
  /** The username of the team member who's the same person, if there's one. */
  githubLogin: string | null;
};

/** A team member who isn't in the recap, though they have tickets in Notion. */
export type MissingMember = {
  login: string;
  personId: string;
  name: string;
};

export type RecapPeople = {
  /** In the order of the columns. */
  people: RecapPerson[];
  missingMembers: MissingMember[];
};

/** How far a ticket is. */
export type RecapStatus = "toDo" | "inProgress" | "done";

/** How the page shows the tickets of each person. */
export type RecapLayout = "chantier" | "status" | "grid";

/** How many tickets there are of each status, and how many of those in progress are almost done. */
export type StatusCounts = Record<RecapStatus | "almostDone", number>;

/** How far some tickets are: in numbers, to tell it in words, and by weight, to draw it. */
export type Summary = { counts: StatusCounts; progress: Progress };

/** A ticket of the sprint, with only what Team Recap needs of it. */
export type RecapTicket = {
  id: UUID;
  title: string;
  /** May refer to a deleted chantier, to ignore. */
  chantierId: UUID | null;
  status: RecapStatus;
  /** Only among those in progress. */
  isAlmostDone: boolean;
  /** In points. `null` without one: `createRecap` then gives it what it counts as in the sprint. */
  weight: number | null;
  /** The GitHub username of who has it in todai. */
  assignee: string | null;
  /** Set if it's synced with a page in Notion. */
  page: {
    url: string | null;
    /** Who has it there, by their ID. `null` until this workspace reads the page, e.g. when a teammate added it. */
    people: string[] | null;
  } | null;
};

export type RecapTickets = {
  /** In the order of the workspace. */
  tickets: RecapTicket[];
  /** Whether the workspace has any synced ticket, in this sprint or not: the people come from them. */
  hasSynced: boolean;
};

export type RecapColumn = {
  /** `null` for the tickets that nobody has. */
  person: RecapPerson | null;
  tickets: RecapTicket[];
} & Summary;

export type Recap = {
  columns: RecapColumn[];
  /** Of the tickets of the columns, each one counted once. */
  total: Summary;
  /** How many tickets only have people who aren't in the recap. */
  outside: number;
  /** How many tickets are in Notion, without knowing who has them. */
  unknown: number;
};

/** The tickets that someone has in a chantier. */
export type ChantierGroup = {
  /** `null` for the tickets without one. */
  chantier: Chantier | null;
  tickets: RecapTicket[];
} & Summary;
