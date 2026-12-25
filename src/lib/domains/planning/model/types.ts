import type { UUID } from "node:crypto";
import type { Day } from "#core/time";
import type { ChantierPage } from "./notionTypes";

/**
 * How far a ticket is: "almostDone" if its status in Notion tells so, else "started" once in progress, and "left" while
 * it's still to do. Or "cancelled", if its status tells so, completed or not: it's then out of the progress.
 */
export type ProgressState =
  "completed" | "almostDone" | "started" | "left" | "cancelled";

/** How many tickets are as far, and weigh the same. */
export type WeightCount = {
  state: ProgressState;
  /** In points. `null` without one: see `typicalWeight`. */
  weight: number | null;
  count: number;
};

/** How far a sprint or a chantier is: about its non-deleted tickets. See `weights.ts` for what's told of it. */
export type Progress = {
  /** Without the cancelled ones, as all that's below but for the last two. */
  count: number;
  completedCount: number;
  /** Those whose status in Notion tells so, not completed yet. */
  almostDoneCount: number;
  /** Those in progress: started, and neither completed nor almost done. */
  startedCount: number;
  cancelledCount: number;
  /** The same tickets, by weight, and the cancelled ones. */
  weights: WeightCount[];
};

/**
 * One of the tickets of a `Progress`, to light up in its bar or its donut: it takes `size` from `start`, of the `total`
 * that those in its state weigh.
 */
export type ProgressSpot = {
  state: ProgressState;
  start: number;
  size: number;
  total: number;
};

/** What the user sets of a sprint. */
export type SprintFields = {
  name: string;
  goal: string | null;
  /** Inclusive, as is `endDay`. */
  startDay: Day;
  endDay: Day;
};

/** A period that tickets are planned in, whether on one of its days or not. */
export type Sprint = { id: UUID } & SprintFields &
  Progress & {
    /** Once it ended, the tickets that the user is still to move or to complete: not those of others, if it's synced. */
    leftCount: number;
    /** Whether the tickets of its page in Notion are kept in it. */
    syncTickets: boolean;
    /** Its page in Notion: its name and its days then come from there. */
    notion: {
      url: string;
      /** Whether Notion still gives it: the user decides what the sprint becomes otherwise. */
      isAvailable: boolean;
    } | null;
  };

/** What the user sets of a chantier. */
export type ChantierFields = {
  name: string;
  /** Markdown. */
  description: string | null;
  /** Format: #RRGGBB. */
  color: string;
};

/** The page of a chantier in Notion, as Notion last told about it. */
export type LinkedPage = {
  pageId: string;
  url: string;
  /** Its last known values. `null` until Notion is asked, e.g. when a teammate added it. */
  page: ChantierPage | null;
  /** Whether Notion still gives it. */
  isAvailable: boolean;
};

/** A body of work that tickets are part of, whenever they're planned. */
export type Chantier = { id: UUID } & ChantierFields &
  Progress & {
    completedAt: Date | null;
    /** Its name and its completion then come from there. */
    notion: LinkedPage | null;
    /** Whether it's only there for the tickets of a synced sprint: it's apart from those of the user. */
    fromSprint: boolean;
    /** Whether the user dismissed it then: it's out of their lists, but its tickets keep it. */
    isDismissed: boolean;
  };
