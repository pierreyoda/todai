import type { Day } from "#core/time";
import type { FoundSprint, NotionSprints, SprintColumns } from "./notionTypes";

/** The IDs of the columns picked for the sprints. Without an end, the start column has both days. */
export type PickedDates = { start: string | null; end: string | null };

/** What's suggested, unless the user picked others. */
export const suggestedDates = ({ suggested }: SprintColumns): PickedDates => ({
  start: suggested?.start.id ?? null,
  end: suggested?.end?.id ?? null,
});

/** The setup of the sprints as `picked`: `null` without a start. */
export const pickedSprints = (
  dataSourceId: string,
  { title, dates }: SprintColumns,
  picked: PickedDates,
): NotionSprints | null => {
  const column = (id: string | null) => dates.find((date) => date.id === id);
  const startColumn = column(picked.start);
  if (!startColumn) return null;
  const endColumn = column(picked.end);
  return {
    dataSourceId,
    title,
    startColumn,
    endColumn: endColumn && endColumn !== startColumn ? endColumn : null,
  };
};

/** Whether some of `sprints` are of use: a database without any has other dates, or isn't one of sprints. */
export const hasSprintsLeft = (
  sprints: readonly FoundSprint[],
  today: Day,
): boolean => sprints.some(({ endDay }) => endDay >= today);

/** What a sprint of Notion changes in todai. */
export const describeChange = (sprint: FoundSprint): string => {
  switch (sprint.change) {
    case "new":
      return "New";
    case "known":
      return "Already in todai";
    case "linked":
      return `Your sprint ${sprint.sprintName} becomes it`;
  }
};
