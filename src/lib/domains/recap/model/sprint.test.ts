import { describe, expect, it } from "vitest";
import type { Sprint } from "#domains/planning";
import { sprintToOpen } from "./sprint";

const sprint = (name: string, startDay: string, endDay: string): Sprint => ({
  id: "0194a0c0-0000-7000-8000-000000000001",
  name,
  goal: null,
  startDay: startDay as Sprint["startDay"],
  endDay: endDay as Sprint["endDay"],
  count: 0,
  completedCount: 0,
  almostDoneCount: 0,
  startedCount: 0,
  cancelledCount: 0,
  weights: [],
  leftCount: 0,
  syncTickets: false,
  notion: null,
});
const sprints = [
  sprint("First", "2026-11-16", "2026-11-27"),
  sprint("Second", "2026-11-30", "2026-12-11"),
  sprint("Third", "2026-12-14", "2026-12-25"),
  sprint("Fourth", "2026-12-28", "2027-01-08"),
];

describe("sprintToOpen", () => {
  it.each([
    ["2026-12-14", "Third"],
    ["2026-12-13", "Third"],
    ["2026-12-26", "Fourth"],
    ["2027-02-01", "Fourth"],
    ["2026-01-01", "First"],
  ] as const)("on %s, opens %s", (today, name) => {
    expect(sprintToOpen(sprints, today)?.name).toBe(name);
  });

  it("opens none without a sprint", () => {
    expect(sprintToOpen([], "2026-12-14")).toBeUndefined();
  });
});
