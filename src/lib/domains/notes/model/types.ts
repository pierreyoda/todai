import type { Day } from "#core/time";

/** A day's note, in Markdown. */
export interface Note {
  day: Day;
  /** Never blank: a note emptied is deleted. */
  content: string;
  /** Whether the user shares it with the team, if the workspace has one: published by the next push. */
  shared: boolean;
  createdAt: Date;
  updatedAt: Date;
}

/** The note that a teammate wrote for a day and shares, as of the last pull. Read-only. */
export interface TeamNote {
  /** Their GitHub username. */
  author: string;
  day: Day;
  /** Never blank. */
  content: string;
  createdAt: Date;
  updatedAt: Date;
}
