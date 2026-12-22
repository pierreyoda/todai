import type { UUID } from "node:crypto";
import type { Day } from "#core/time";

/** How far a sprint or a chantier is: about its non-deleted tickets. */
export type Progress = { count: number; completedCount: number };

/** What the user sets of a sprint. */
export type SprintFields = {
  name: string;
  goal: string | null;
  /** Inclusive, as is `endDay`. */
  startDay: Day;
  endDay: Day;
};

/** A period that tickets are planned in, whether on one of its days or not. */
export type Sprint = { id: UUID } & SprintFields & Progress;

/** What the user sets of a chantier. */
export type ChantierFields = {
  name: string;
  /** Markdown. */
  description: string | null;
  /** Format: #RRGGBB. */
  color: string;
};

/** A body of work that tickets are part of, whenever they're planned. */
export type Chantier = { id: UUID } & ChantierFields &
  Progress & { completedAt: Date | null };
