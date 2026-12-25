import type { UUID } from "node:crypto";

import type { Day, Month } from "#core/time";
import type { TicketLink } from "../links/model/types";

/** A month's statistics about its non-deleted tickets. */
export interface TicketMonth {
  month: Month;
  count: number;
  completedCount: number;
  estimatedMinutes: number;
  estimatedPoints: number;
}

/** Where a ticket is put next to another one, e.g. when reordering them. */
export type Placement = "before" | "after";

/** A ticket's estimate: either a duration or story points. */
export type Estimate =
  | {
      unit: "minutes";
      /** Positive integer, at most 24 × 60. */
      value: number;
    }
  | {
      unit: "points";
      /** Positive integer, at most 100. */
      value: number;
    };

/** Which tickets a view shows, all in the order of the workspace. */
export type TicketScope =
  | { kind: "day"; day: Day }
  /** The incomplete tickets having neither a day nor a sprint. */
  | { kind: "backlog" }
  | { kind: "sprint"; id: UUID }
  | { kind: "chantier"; id: UUID };

/** What a ticket can be planned in, besides a day. */
export type PlanningGroupKind = "sprint" | "chantier";

/** Where a new ticket is planned: nowhere, i.e. in the backlog, if left empty. */
export interface Planning {
  day?: Day;
  sprintId?: UUID;
  chantierId?: UUID;
}

export interface Ticket {
  /** UUID v7. */
  id: UUID;
  /** `null` while it's not planned on a day. */
  day: Day | null;
  /** May refer to a deleted sprint, to ignore; as may `chantierId` to a chantier. */
  sprintId: UUID | null;
  chantierId: UUID | null;
  /** A GitHub username, in lowercase. */
  assignee: string | null;
  title: string;
  description: string | null;
  completed: boolean;
  position: string;
  estimate: Estimate | null;
  createdAt: Date;
  updatedAt: Date;
  completedAt: Date | null;
  deletedAt: Date | null;
  /** Shown as such, and in the board's "Urgent" column until started. */
  urgent: boolean;
  /**
   * When it was started, i.e. put in the board's "Doing" column. Kept once completed, so that reopened, it's back
   * there.
   */
  startedAt: Date | null;
  /** IDs of its non-deleted tags, to resolve against the tags list (`list_tags`). */
  tagIds: readonly UUID[];
  /** In the order they were added. */
  links: readonly TicketLink[];
  /** Set if it's synced with a page in Notion: its title, its completion and its chantier then come from there. */
  notion?: SyncedPage | null;
}

/** The tickets that Notion tells are in a sprint, but aren't in todai. */
export interface SprintOffer {
  sprintId: UUID;
  /** In the order of the workspace. */
  tickets: readonly Ticket[];
}

/** The page in Notion of a synced ticket. */
export interface SyncedPage {
  pageId: string;
  /** Whether it also decides if the ticket is started, and its estimate. */
  decides: { progress: boolean; estimate: boolean };
  /** Whether its sprint comes from there too: it can't be changed until this sprint ends. */
  isPlaced: boolean;
}

/** A ticket planned on a day, e.g. of a month. */
export type DayTicket = Ticket & { day: Day };
