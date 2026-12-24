import type { Progress, ProgressSpot } from "./types";

/** A part of the tickets of a `Progress`: each of them is in one only. */
export type ProgressPart = { state: ProgressSpot["state"]; count: number };

/** All of them, even empty, from the closest to being completed. */
export const progressParts = ({
  count,
  completedCount,
  almostDoneCount,
  startedCount,
}: Progress): ProgressPart[] => [
  { state: "completed", count: completedCount },
  { state: "almostDone", count: almostDoneCount },
  { state: "started", count: startedCount },
  {
    state: "left",
    count: Math.max(count - completedCount - almostDoneCount - startedCount, 0),
  },
];

/** Rounded down: 100% only once all are completed. */
export const completedPercent = ({
  count,
  completedCount,
}: Progress): number =>
  count === 0 ? 0 : Math.floor((completedCount / count) * 100);
