import { afterEach, describe, expect, it, vi } from "vitest";
import { progressAmong, progressParts } from "#domains/planning";
import { at, chart, completed, ticket } from "./fixtures";
import { createScope } from "./scope";
import { sprintProgress } from "./sprintProgress";
import type { ChartTicket, PlanningChart } from "./types";

/** Two weeks from a Monday, with a first weekend on the 12th and the 13th. */
const SPRINT = { startDay: "2026-12-07", endDay: "2026-12-20" };

const progressOf = (data: PlanningChart, now: Date, days = SPRINT) =>
  sprintProgress(data, createScope(data, now), days);

/** `(completed, scope)` of each point. */
const totals = (data: PlanningChart, now: Date) =>
  progressOf(data, now).chart.points.map((it) => [it.completed, it.scope]);

afterEach(() => vi.unstubAllEnvs());

describe("sprintProgress", () => {
  it("tells what was completed at the end of each day, then now", () => {
    const data = chart([
      completed(at("2026-12-01")),
      completed(at("2026-12-07", 0)),
      completed(at("2026-12-08", 23), { weight: 3 }),
      completed(at("2026-12-09", 9)),
      ticket(),
    ]);
    const { chart: shown, state } = progressOf(data, at("2026-12-09", 12));
    expect(state).toBe("current");
    expect(shown.points.map((it) => [it.label, it.completed])).toEqual([
      ["Before Mon 7", 5],
      ["Mon 7", 10],
      ["Tue 8", 13],
      ["Wed 9", 18],
    ]);
    expect(shown.points.at(-1)?.at).toBe(at("2026-12-09", 12).getTime());
    expect(shown.points[2]?.change).toMatchObject({ completed: 3, scope: 0 });
  });

  it("ends with the progress of the header", () => {
    const tickets: ChartTicket[] = [
      completed(at("2026-12-08"), { weight: null }),
      completed(at("2026-12-01"), { weight: 8 }),
      // By the clock of a teammate
      completed(at("2026-12-10")),
      ticket({ state: "almostDone", almostDoneAt: at("2026-12-08") }),
      ticket({ state: "started", weight: 13 }),
      ticket({ stays: [{ joinedAt: at("2026-12-10"), leftAt: null }] }),
      ticket({ stays: [] }),
      ticket({ state: "cancelled", weight: 21 }),
      ticket({ isHere: false, stays: [] }),
      ticket({
        isHere: false,
        stays: [{ joinedAt: null, leftAt: at("2026-12-08") }],
      }),
    ];
    const last = progressOf(chart(tickets), at("2026-12-09", 12)).chart.points;
    const header = progressParts(
      progressAmong(
        tickets.filter((it) => it.isHere),
        { stateOf: (it) => it.state, weightOf: (it) => it.weight },
      ),
    );
    const weightOf = (state: string) =>
      header.find((it) => it.state === state)?.weight ?? 0;
    expect(last.at(-1)).toMatchObject({
      completed: weightOf("completed"),
      almostDone: weightOf("completed") + weightOf("almostDone"),
      scope:
        weightOf("completed") +
        weightOf("almostDone") +
        weightOf("started") +
        weightOf("left"),
    });
  });

  it("follows the tickets that enter and leave", () => {
    const data = chart([
      ticket(),
      ticket({
        weight: 8,
        stays: [{ joinedAt: at("2026-12-08", 10), leftAt: null }],
      }),
      ticket({
        weight: 2,
        isHere: false,
        stays: [{ joinedAt: null, leftAt: at("2026-12-09", 10) }],
      }),
      // Deleted, then restored
      ticket({
        weight: 1,
        stays: [
          { joinedAt: null, leftAt: at("2026-12-08", 1) },
          { joinedAt: at("2026-12-10", 1), leftAt: null },
        ],
      }),
      // Created since, but not known to have been added
      ticket({ weight: 4, createdAt: at("2026-12-10", 8) }),
    ]);
    expect(totals(data, at("2026-12-10", 12)).map((it) => it[1])).toEqual([
      8, 8, 15, 13, 18,
    ]);
    expect(progressOf(data, at("2026-12-10", 12)).scopeNote).toBe(
      "The scope went up by 10 points since its start",
    );
  });

  it("completes a ticket in the scope from when it's in it", () => {
    const data = chart([
      completed(at("2026-12-07", 9), {
        stays: [{ joinedAt: at("2026-12-08", 9), leftAt: null }],
      }),
    ]);
    expect(totals(data, at("2026-12-08", 12))).toEqual([
      [0, 0],
      [0, 0],
      [5, 5],
    ]);
  });

  it("has an even pace that rests on the weekends", () => {
    const data = chart([ticket({ weight: 100 })]);
    const { pace, bands } = progressOf(data, at("2026-12-09")).chart;
    expect(pace.map((it) => it.value)).toEqual([
      0, 10, 20, 30, 40, 50, 50, 50, 60, 70, 80, 90, 100, 100, 100,
    ]);
    expect(bands).toEqual([
      {
        from: at("2026-12-12").getTime(),
        to: at("2026-12-14").getTime(),
      },
      {
        from: at("2026-12-19").getTime(),
        to: at("2026-12-21").getTime(),
      },
    ]);
    const weekend = { startDay: "2026-12-12", endDay: "2026-12-13" };
    const only = progressOf(data, at("2026-12-12", 12), weekend);
    expect(only.chart.pace.map((it) => it.value)).toEqual([0, 50, 100]);
    expect(only.summary).toBe(
      "0 of 100 points completed, 25 points behind an even pace",
    );
  });

  it.each([
    [30, "30 of 100 points completed, 5 points ahead of an even pace"],
    [25, "25 of 100 points completed, on an even pace"],
    [24, "24 of 100 points completed, 1 point behind an even pace"],
  ])("compares %i points with the pace of the moment", (weight, summary) => {
    const data = chart([
      completed(at("2026-12-08"), { weight }),
      ticket({ weight: 100 - weight }),
    ]);
    // In the middle of the third day of ten
    expect(progressOf(data, at("2026-12-09", 12)).summary).toBe(summary);
  });

  it("counts tickets if none has a weight", () => {
    const data = chart([
      completed(at("2026-12-08"), { weight: null }),
      ticket({ weight: null }),
      ticket({ weight: null }),
    ]);
    const { chart: shown, summary } = progressOf(data, at("2026-12-09", 12));
    expect(shown.unit).toBe("tickets");
    expect(summary).toBe("1 of 3 tickets completed, on an even pace");
  });

  it("tells what was completed after the end", () => {
    const data = chart([
      completed(at("2026-12-20", 23)),
      completed(at("2026-12-21", 0), { weight: 9 }),
      ticket(),
    ]);
    const ended = progressOf(data, at("2026-12-24"));
    expect(ended.state).toBe("ended");
    expect(ended.chart.points).toHaveLength(15);
    expect(ended.summary).toBe(
      "5 of 19 points completed at its end, and 9 points after it",
    );
  });

  it("only gives the scope of one that didn't start", () => {
    const future = progressOf(chart([ticket()]), at("2026-12-06", 23));
    expect(future.state).toBe("future");
    expect(future.summary).toBe("Starts on Dec 7, with 5 points");
    expect(future.chart.points).toEqual([]);
  });

  it.each([
    ["2026-12-01", null],
    ["2026-12-07", null],
    ["2026-12-09", "2026-12-09"],
    ["2026-12-30", "2026-12-21"],
  ])("estimates the scope before the record of %s", (recorded, until) => {
    const data = chart([ticket()], { recordedAt: at(recorded, 15) });
    const progress = progressOf(data, at("2026-12-31"));
    expect(progress.chart.estimatedUntil).toBe(until && at(until).getTime());
    expect(progress.estimateNote === null).toBe(until === null);
  });

  it("keeps whole days when the clocks change", () => {
    vi.stubEnv("TZ", "Europe/Paris");
    const days = { startDay: "2026-10-19", endDay: "2026-11-01" };
    const { chart: shown } = progressOf(
      chart([
        completed(at("2026-10-25", 23), { createdAt: at("2026-10-01") }),
        ticket({ createdAt: at("2026-10-01") }),
      ]),
      at("2026-10-27", 12),
      days,
    );
    // It lasts 25 hours
    const sunday = shown.points[7];
    expect(sunday).toMatchObject({ label: "Sun 25", completed: 5 });
    expect((sunday?.at ?? 0) - (shown.points[6]?.at ?? 0)).toBe(25 * 3_600_000);
    expect(shown.points).toHaveLength(10);
  });
});
