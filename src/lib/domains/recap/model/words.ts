import { type Day, formatRelativeDay, formatWeek } from "#core/time";
import { formatDueDay, type Sprint, sprintState } from "#domains/planning";
import { groupBy } from "#shared/utils/groupBy.ts";
import type { RecapPerson, StatusCounts } from "./types";

/** E.g. "1 ticket", "3 tickets". */
export const plural = (count: number, one: string, many = `${one}s`): string =>
  `${count} ${count === 1 ? one : many}`;

/** All that's left of `counts`, e.g. "1 almost done", "2 in progress" and "3 to do". */
export const leftWords = ({
  almostDone,
  inProgress,
  toDo,
}: StatusCounts): string[] =>
  [
    almostDone > 0 && `${almostDone} almost done`,
    inProgress > almostDone && `${inProgress - almostDone} in progress`,
    toDo > 0 && `${toDo} to do`,
  ].filter((words) => words !== false);

/** What's left, first of all what's in progress, or else that nothing is, e.g. "2 in progress", "3 to do". */
export const describeLeft = (counts: StatusCounts): string => {
  const ongoing = counts.inProgress - counts.almostDone;
  if (ongoing > 0) return `${ongoing} in progress`;
  return leftWords(counts)[0] ?? "Done";
};

/** All of `counts`, e.g. "1 done, 2 almost done, 3 to do". */
export const describeCounts = (counts: StatusCounts): string =>
  [counts.done > 0 && `${counts.done} done`, ...leftWords(counts)]
    .filter(Boolean)
    .join(", ");

/** E.g. "Dec 20", with the year if it's another one than now. */
export const formatDue = (day: Day, today: Day): string =>
  day.slice(0, 4) === today.slice(0, 4)
    ? formatWeek({ start: day, end: day })
    : formatDueDay(day);

const DAY_MS = 24 * 60 * 60 * 1000;
const daysBetween = (start: Day, end: Day): number =>
  Math.round((Date.parse(end) - Date.parse(start)) / DAY_MS);

/** Where `sprint` is, e.g. "12 days left". */
export const describeDays = (
  sprint: Pick<Sprint, "startDay" | "endDay">,
  today: Day,
): string => {
  switch (sprintState(sprint, today)) {
    case "ended":
      return `Ended ${formatRelativeDay(sprint.endDay, today)}`;
    case "upcoming":
      return `Starts ${formatRelativeDay(sprint.startDay, today)}`;
    case "current": {
      const days = daysBetween(today, sprint.endDay);
      return days === 0 ? "Last day" : `${plural(days, "day")} left`;
    }
  }
};

/** How to call each of `people` by their ID: by their first name, unless several have it. */
export const shortNames = (
  people: readonly Pick<RecapPerson, "id" | "name">[],
): ReadonlyMap<string, string> => {
  const firstName = (name: string) => name.trim().split(/\s+/)[0] ?? name;
  const byFirstName = groupBy(people, ({ name }) => firstName(name));
  return new Map(
    people.map(({ id, name }) => {
      const first = firstName(name);
      const isOnly = byFirstName.get(first)?.length === 1;
      return [id, isOnly ? first : name];
    }),
  );
};
