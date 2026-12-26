import { describe, expect, it } from "vitest";
import { status } from "../../model/fixtures";
import { completionDates } from "./dates";
import type { TicketStatus } from "./types";

const COLUMNS = [
  { id: "d-prod", name: "Date PROD" },
  { id: "d-review", name: "Date review" },
];

const datesOf = (...statuses: Partial<TicketStatus>[]) => {
  const { columns, without, missing } = completionDates({
    statuses: statuses.map(({ name = "", ...values }) => ({
      ...status(name),
      ...values,
    })),
    isArranged: false,
    dateColumns: COLUMNS,
  });
  const names = (some: { name: string }[]) => some.map(({ name }) => name);
  return [names(columns), names(without), names(missing)];
};

describe("completionDates", () => {
  it("gives the columns of the finished statuses only", () => {
    expect(
      datesOf(
        { name: "Review", dateColumnId: "d-review" },
        { name: "Prod", isFinished: true, dateColumnId: "d-prod" },
        { name: "Hotfix", isFinished: true, dateColumnId: "d-prod" },
      ),
    ).toEqual([["Date PROD"], [], []]);
  });

  it("tells those without a column, or whose column is gone", () => {
    expect(
      datesOf(
        { name: "Done", isFinished: true },
        { name: "Prod", isFinished: true, isDateColumnMissing: true },
        { name: "Dropped", isFinished: true, isCancelled: true },
      ),
    ).toEqual([[], ["Done"], ["Prod"]]);
  });
});
