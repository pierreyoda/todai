import { addDays, type Day } from "#core/time";
import type { Sprint, SprintFields } from "./types";

export type SprintState = "current" | "upcoming" | "ended";

export const sprintState = (
  { startDay, endDay }: Pick<Sprint, "startDay" | "endDay">,
  today: Day,
): SprintState => {
  if (endDay < today) return "ended";
  return startDay > today ? "upcoming" : "current";
};

/** `sprints` (the soonest first) by state: the ended ones are the most recent first. */
export const sprintsByState = (sprints: readonly Sprint[], today: Day) => {
  const inState = (state: SprintState) =>
    sprints.filter((sprint) => sprintState(sprint, today) === state);
  return {
    current: inState("current"),
    upcoming: inState("upcoming"),
    ended: inState("ended").reverse(),
  };
};

/** Whether nobody made anything of a sprint that comes from Notion: it's of no use once it ended. */
export const isUnused = ({ notion, count, goal }: Sprint): boolean =>
  !!notion?.isAvailable && count === 0 && !goal;

/** Where to move what's left of `sprint` once it ended: the first of `sprints` after it that isn't over too. */
export const nextSprint = (
  sprints: readonly Sprint[],
  sprint: Pick<Sprint, "id" | "startDay">,
  today: Day,
): Sprint | undefined =>
  sprints.find(
    (other) =>
      other.id !== sprint.id &&
      other.startDay >= sprint.startDay &&
      sprintState(other, today) !== "ended",
  );

/**
 * The sprint to offer to sync the tickets of, once the last synced one, `from`, is on its last day or over: the next one
 * in Notion, if it isn't synced yet.
 */
export const nextToSync = (
  sprints: readonly Sprint[],
  today: Day,
): { from: Sprint; to: Sprint } | undefined => {
  const from = sprints.findLast(
    ({ syncTickets, endDay }) => syncTickets && endDay <= today,
  );
  const to =
    from &&
    nextSprint(
      sprints.filter(({ notion }) => notion?.isAvailable),
      from,
      today,
    );
  return from && to && !to.syncTickets ? { from, to } : undefined;
};

/** The sprint that ended last, if some of its tickets are still to be moved or completed. Older ones are let go. */
export const unfinishedSprint = (
  sprints: readonly Sprint[],
  today: Day,
): Sprint | undefined => {
  const [last] = sprintsByState(sprints, today).ended;
  return last && last.leftCount > 0 ? last : undefined;
};

/** Those a ticket can be planned in: not the ended ones, unless it's already `selected`. */
export const sprintOptions = (
  sprints: readonly Sprint[],
  selected: Sprint["id"] | null,
  today: Day,
): Sprint[] =>
  sprints.filter(
    (sprint) =>
      sprint.id === selected || sprintState(sprint, today) !== "ended",
  );

/** Two weeks, as most sprints. */
const DEFAULT_DAYS = 14;

/** A new sprint as first suggested: right after the last one, and numbered after it, e.g. "Sprint 13". */
export const suggestSprint = (
  sprints: readonly Sprint[],
  today: Day,
): SprintFields => {
  const last = sprints.at(-1);
  const afterLast = last && addDays(last.endDay, 1);
  const startDay = afterLast && afterLast > today ? afterLast : today;
  const numbered = last?.name.match(/^(.*?)(\d+)$/);
  return {
    name: numbered
      ? `${numbered[1]}${Number(numbered[2]) + 1}`
      : last
        ? ""
        : "Sprint 1",
    goal: null,
    startDay,
    endDay: addDays(startDay, DEFAULT_DAYS - 1),
  };
};

const DAY_MS = 24 * 60 * 60 * 1000;

/** The end of a sprint once it's moved to start on `startDay`: as long as it was, unless its days were reversed. */
export const endAfterMove = (
  sprint: Pick<Sprint, "startDay" | "endDay">,
  startDay: Day,
): Day => {
  const length = Date.parse(sprint.endDay) - Date.parse(sprint.startDay);
  return addDays(startDay, Math.max(0, Math.round(length / DAY_MS)));
};
