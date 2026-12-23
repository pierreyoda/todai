import { type Day, formatRelativeDay, formatWeek } from "#core/time";
import { formatDueDay, type Sprint, sprintState } from "#domains/planning";
import { groupBy } from "#shared/utils/groupBy.ts";
import type { RecapPerson, StatusCounts } from "./types";

/** E.g. "1 ticket", "3 tickets". */
export const plural = (count: number, one: string, many = `${one}s`): string =>
  `${count} ${count === 1 ? one : many}`;

/** What's left, or else that nothing is, e.g. "2 in progress", "3 to do". */
export const describeLeft = ({ inProgress, toDo }: StatusCounts): string => {
  if (inProgress > 0) return `${inProgress} in progress`;
  return toDo > 0 ? `${toDo} to do` : "Done";
};

/** All of `counts`, e.g. "1 done, 2 in progress, 3 to do". */
export const describeCounts = ({
  done,
  inProgress,
  toDo,
}: StatusCounts): string =>
  [
    done > 0 && `${done} done`,
    inProgress > 0 && `${inProgress} in progress`,
    toDo > 0 && `${toDo} to do`,
  ]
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
