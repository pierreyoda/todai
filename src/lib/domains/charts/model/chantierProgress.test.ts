import { describe, expect, it } from "vitest";
import { addDays } from "#core/time";
import { chantierProgress } from "./chantierProgress";
import { at, chart, completed, ticket } from "./fixtures";
import { createScope } from "./scope";
import type { ChartTicket } from "./types";

/** A Wednesday, in the seventh week from Monday 2 November. */
const NOW = at("2026-12-16", 12);
const FIRST_WEEK = "2026-11-02";

/** As many tickets of a point as in `counts`, completed in each week from the first one. */
const weekly = (...counts: number[]): ChartTicket[] =>
  counts.flatMap((count, week) =>
    Array.from({ length: count }, () =>
      completed(at(addDays(FIRST_WEEK, week * 7 + 2)), { weight: 1 }),
    ),
  );

const left = (weight: number) => ticket({ weight });

const progressOf = (tickets: ChartTicket[], due: string | null = null) => {
  const data = chart(tickets, { recordedAt: at("2026-11-20") });
  return chantierProgress(data, createScope(data, NOW), due);
};

describe("chantierProgress", () => {
  it("tells what was completed at the end of each week, then now", () => {
    const shown = progressOf([...weekly(2, 3, 2, 1, 1, 1, 4), left(6)]).chart;
    expect(shown?.points.map((it) => [it.label, it.completed])).toEqual([
      ["Before Oct 26", 0],
      ["Week of Oct 26", 0],
      ["Week of Nov 2", 2],
      ["Week of Nov 9", 5],
      ["Week of Nov 16", 7],
      ["Week of Nov 23", 8],
      ["Week of Nov 30", 9],
      ["Week of Dec 7", 10],
      ["Week of Dec 14", 14],
    ]);
    expect(shown?.estimatedUntil).toBe(at("2026-11-20").getTime());
    expect(shown?.ticks.map((it) => it.label)).toEqual([
      "Oct",
      "Nov",
      "Dec",
      "Jan",
    ]);
  });

  it("likely ends between its fast and its slow pace", () => {
    // 3 a week at best, 1 at worst, and 6 left: the current week tells nothing
    const progress = progressOf([...weekly(3, 3, 3, 1, 1, 1, 0), left(6)]);
    expect(progress.forecast).toEqual({
      early: "2026-12-30",
      late: "2027-01-27",
    });
    expect(progress.summary).toBe("Likely completed between Dec 30 and Jan 27");
    expect(progress.note).toContain("the last 6 weeks");
    expect(progress.total).toBe("12 of 18 points completed");
    expect(progress.estimateNote).toContain("before Nov 20 is an estimate");
    expect(progress.chart?.to).toBe(at("2027-01-28").getTime());
  });

  it("only uses the last weeks", () => {
    const { forecast } = progressOf([...weekly(0, 20, 2, 2, 2, 2, 2), left(2)]);
    // The week of 20 is one of the last 6
    expect(forecast?.late).toBe("2026-12-23");
    expect(forecast?.early).toBe("2026-12-18");
  });

  it("needs enough completed tickets and weeks", () => {
    const summary = "Not enough completed tickets yet";
    for (const tickets of [
      [...weekly(9), left(1)],
      [left(1)],
      // The first one is 3 weeks before this one
      [...weekly(0, 0, 0, 5, 5, 5), left(1)],
    ])
      expect(progressOf(tickets)).toMatchObject({ summary, chart: null });
    expect(progressOf([...weekly(0, 0, 5, 5), left(1)]).chart).not.toBeNull();
    // But what's completed, and why there's no date
    expect(progressOf([...weekly(1), left(2)])).toMatchObject({
      total: "1 of 3 points completed",
      note: "Its progress shows after 10 completed tickets and 4 weeks: 1 is completed",
      estimateNote: null,
    });
  });

  it("only tells the earliest end if some weeks completed nothing", () => {
    const { summary, forecast } = progressOf([
      ...weekly(9, 0, 0, 0, 1, 2),
      left(8),
    ]);
    expect(summary).toBe("Not completed before Dec 30");
    // Nothing to draw between two dates
    expect(forecast).toBeNull();
  });

  it("tells nothing of an end that's more than a year away", () => {
    const { summary } = progressOf([...weekly(3, 3, 3, 1, 1, 1, 0), left(90)]);
    expect(summary).toBe("Not completed before Jul 14, 2027");
  });

  it("tells that nothing was completed for long", () => {
    const old = Array.from({ length: 12 }, () => completed(at("2026-10-20")));
    const { summary, forecast, chart: shown } = progressOf([...old, left(3)]);
    expect(summary).toBe("Nothing completed in the last 6 weeks");
    expect(forecast).toBeNull();
    expect(shown).not.toBeNull();
  });

  it("tells that it's completed, however few its tickets are", () => {
    const {
      summary,
      note,
      chart: shown,
    } = progressOf([...weekly(1), ticket({ state: "cancelled" })]);
    expect(summary).toBe("All the tickets are completed");
    expect(note).toBeNull();
    expect(shown?.points.at(-1)).toMatchObject({ completed: 1, scope: 1 });
  });

  it("shows the last 26 weeks at most", () => {
    const { chart: shown } = progressOf([
      ...weekly(3, 3, 3, 1, 1, 1),
      completed(at("2025-01-08"), { weight: 1 }),
      left(1),
    ]);
    expect(shown?.points).toHaveLength(27);
    expect(shown?.points[0]).toMatchObject({ completed: 0 });
  });

  it("shows the due day, if it's near", () => {
    const tickets = [...weekly(3, 3, 3, 1, 1, 1), left(6)];
    expect(progressOf(tickets, "2027-01-29").due?.label).toBe("Due Jan 29");
    expect(progressOf(tickets, "2026-12-01").due?.label).toBe("Due Dec 1");
    expect(progressOf(tickets, "2026-01-01").due).toBeNull();
    expect(progressOf(tickets, "2029-01-01").due).toBeNull();
  });
});
