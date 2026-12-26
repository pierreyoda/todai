import { describe, expect, it } from "vitest";
import { at, chart, completed, status, ticket } from "./fixtures";
import { statusDays, statusTimes } from "./statuses";
import type { ChartTicket } from "./types";

const NOW = at("2026-12-16", 9);
const STATUSES = [
  status("Doing"),
  status("Review"),
  status("Ready", { isAlmostDone: true }),
  status("Done", { isFinished: true }),
  status("Dropped", { isCancelled: true }),
];

/** Gets each status on the day given. */
const dates = (days: Record<string, string>) =>
  Object.entries(days).map(([statusId, day]) => ({ statusId, gotAt: at(day) }));

const started = (statusId: string, day?: string, values = {}): ChartTicket =>
  ticket({
    state: "started",
    statusId,
    dates: day ? dates({ [statusId]: day }) : [],
    ...values,
  });

const daysOf = (tickets: ChartTicket[]) =>
  statusDays(chart(tickets, { statuses: STATUSES }), NOW);

describe("statusDays", () => {
  it("has a row by status in its order, with the days of each ticket", () => {
    const { rows, summary, note } = daysOf([
      started("Ready", "2026-12-15", { state: "almostDone" }),
      started("Doing", "2026-12-02"),
      started("Doing", "2026-12-06"),
      started("Doing", "2026-12-16"),
    ]);
    expect(
      rows.map((row) => [
        row.label,
        row.tickets.map((it) => [it.days, it.isLong]),
      ]),
    ).toEqual([
      [
        "Doing",
        [
          [0, false],
          [10, false],
          [14, true],
        ],
      ],
      ["Ready", [[1, false]]],
    ]);
    expect(summary).toBe(
      "1 of 4 tickets in progress has been in the same status for more than 10 days",
    );
    expect(note).toBeNull();
  });

  it("only has those in progress", () => {
    const day = dates({ Doing: "2026-12-01" });
    const { rows, summary } = daysOf([
      ticket({ statusId: "Doing", dates: day }),
      completed(at("2026-12-10"), { statusId: "Doing", dates: day }),
      ticket({ state: "cancelled", statusId: "Doing", dates: day }),
      started("Doing", "2026-12-01", { isHere: false }),
    ]);
    expect(rows).toEqual([]);
    expect(summary).toBe("No ticket is in progress");
  });

  it("counts those without a date for their status", () => {
    const { rows, note, summary } = daysOf([
      started("Doing"),
      // For another one
      started("Review", undefined, {
        dates: dates({ Doing: "2026-12-01" }),
        startedAt: at("2026-12-01"),
      }),
      ticket({ state: "started" }),
    ]);
    expect(rows).toEqual([]);
    expect(note).toBe("3 tickets in progress have no date for their status");
    expect(summary).toBe(
      "3 tickets in progress, none for more than 10 days in the same status",
    );
  });

  it("has those that aren't in Notion since they were started", () => {
    const { rows } = daysOf([
      ticket({
        state: "started",
        isSynced: false,
        startedAt: at("2026-12-13", 23),
      }),
    ]);
    expect(rows).toMatchObject([
      { label: "In progress in todai", status: null, tickets: [{ days: 3 }] },
    ]);
  });
});

describe("statusTimes", () => {
  const timesOf = (tickets: ChartTicket[]) => {
    const { rows, ...others } = statusTimes(
      chart(tickets, { statuses: STATUSES }),
    );
    return {
      ...others,
      rows: rows.map((it) => [it.status.name, it.median, it.count]),
    };
  };
  const several = (count: number, days: Record<string, string>) =>
    Array.from({ length: count }, () =>
      completed(at("2026-12-10"), { dates: dates(days) }),
    );

  it("gives the median of the tickets that have a date", () => {
    const times = timesOf([
      ...several(3, { Doing: "2026-12-01", Review: "2026-12-03" }),
      ...several(3, { Doing: "2026-12-01", Review: "2026-12-07" }),
      ...several(2, { Ready: "2026-12-09" }),
      ...several(1, {}),
    ]);
    expect(times).toEqual({
      completedCount: 9,
      isKnown: true,
      rows: [
        ["Doing", 4, 6],
        ["Review", 5, 6],
        ["Ready", null, 2],
      ],
      summary: "Review usually takes the longest: 5 days",
    });
  });

  it("goes until the next date that there is", () => {
    const { rows } = timesOf(
      several(5, { Doing: "2026-12-01", Ready: "2026-12-04" }),
    );
    expect(rows).toEqual([
      ["Doing", 3, 5],
      ["Review", null, 0],
      ["Ready", 6, 5],
    ]);
  });

  it("follows the order of the statuses within a day", () => {
    const { rows } = timesOf(
      several(5, { Review: "2026-12-01", Doing: "2026-12-01" }),
    );
    expect(rows.slice(0, 2)).toEqual([
      ["Doing", 0, 5],
      ["Review", 9, 5],
    ]);
  });

  it("ignores a date after the completion, and those not completed", () => {
    const { rows, isKnown, summary } = timesOf([
      ...several(5, { Doing: "2026-12-01", Review: "2026-12-12" }),
      started("Doing", "2026-12-01"),
      completed(at("2026-12-10"), {
        isHere: false,
        dates: dates({ Doing: "2026-12-01" }),
      }),
    ]);
    expect(rows.slice(0, 2)).toEqual([
      ["Doing", 9, 5],
      ["Review", null, 0],
    ]);
    expect(isKnown).toBe(false);
    expect(summary).toBe("Not enough completed tickets with dates yet");
  });
});
