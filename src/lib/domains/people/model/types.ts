import type { UUID } from "node:crypto";
import type { Hue } from "#shared/ui/props.ts";

/** Someone who has tickets in Notion, for the user to pick. */
export type TicketPerson = {
  /** Notion's, as for everyone here. */
  id: string;
  name: string;
  isMe: boolean;
  /** How many tickets they have in the sprint that was asked. */
  tickets: number;
};

/** Someone that the user picked: one of the people of their team. */
export type TeamPerson = {
  id: string;
  name: string;
  isMe: boolean;
  /** The username of the team member who's the same person, if there's one. */
  githubLogin: string | null;
  /** What tells them apart from the rest of the team: given by the query, as it depends on who else is in it. */
  hue?: Hue;
};

/** A team member who isn't picked, though they have tickets in Notion. */
export type MissingMember = {
  login: string;
  personId: string;
  name: string;
};

/** Someone picked who's certainly a team member, for the user to confirm: e.g. one who joined the team since. */
export type MemberSuggestion = {
  personId: string;
  login: string;
};

export type TeamPeople = {
  /** In the order that the user gave them. */
  people: TeamPerson[];
  suggestions: MemberSuggestion[];
  missingMembers: MissingMember[];
};

/** What tells who has a ticket: see `createFindHolders`. */
export type Held = {
  /** The GitHub username of who has it in todai. */
  assignee: string | null;
  /** Whether it's synced with a page in Notion. */
  isSynced: boolean;
  /** Who has it there, by their ID. `null` until this workspace reads the page, e.g. when a teammate added it. */
  people: readonly string[] | null;
};

/** Tickets of the sprints and of the chantiers that are in the same place, as far, and had by the same people. */
export type PeopleTickets = Held & {
  /** May refer to a deleted chantier, to ignore. */
  chantierId: UUID | null;
  /** Whether they're in the sprint that was asked. */
  isInSprint: boolean;
  /** As the `ProgressState` of domains/planning. */
  state: "completed" | "almostDone" | "started" | "left" | "cancelled";
  /** The points of each one, if they have some. */
  weight: number | null;
  /** How many they are. */
  count: number;
};
