import type { Day } from "#core/time";
import { type Sprint, sprintsByState } from "#domains/planning";

/** The sprint that Team Recap opens on: the current one, else the next one, else the last that ended. */
export const sprintToOpen = (
  sprints: readonly Sprint[],
  today: Day,
): Sprint | undefined => {
  const { current, upcoming, ended } = sprintsByState(sprints, today);
  return current[0] ?? upcoming[0] ?? ended[0];
};
