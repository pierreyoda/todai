import { describe, expect, it } from "vitest";
import {
  endAfterMove,
  isUnused,
  nextSprint,
  nextToSync,
  sprintOptions,
  sprintState,
  sprintsByState,
  suggestSprint,
  unfinishedSprint,
} from "./sprints";
import type { Sprint } from "./types";

const TODAY = "2027-01-15";
const sprint = (
  name: string,
  startDay: string,
  endDay: string,
  [completedCount, count] = [0, 0],
): Sprint => ({
  id: name as Sprint["id"],
  name,
  goal: null,
  startDay,
  endDay,
  count,
  completedCount,
  almostDoneCount: 0,
  startedCount: 0,
  cancelledCount: 0,
  weights: [],
  leftCount: endDay < TODAY ? count - completedCount : 0,
  syncTickets: false,
  notion: null,
});

const older = sprint("Sprint 1", "2026-12-07", "2026-12-18", [1, 3]);
const ended = sprint("Sprint 2", "2026-12-21", "2027-01-01", [2, 3]);
const current = sprint("Sprint 3", "2027-01-04", "2027-01-15");
const upcoming = sprint("Sprint 4", "2027-01-18", "2027-01-29");
const all = [older, ended, current, upcoming];

describe("sprintState", () => {
  it("includes both of its days", () => {
    expect(sprintState(current, "2027-01-03")).toBe("upcoming");
    expect(sprintState(current, "2027-01-04")).toBe("current");
    expect(sprintState(current, "2027-01-15")).toBe("current");
    expect(sprintState(current, "2027-01-16")).toBe("ended");
  });
});

describe("sprintsByState", () => {
  it("lists the ended ones from the most recent", () => {
    expect(sprintsByState(all, TODAY)).toEqual({
      current: [current],
      upcoming: [upcoming],
      ended: [ended, older],
    });
  });
});

describe("isUnused", () => {
  it("is only for a sprint from Notion with neither a ticket nor a goal", () => {
    const fromNotion = {
      ...current,
      notion: { url: "https://notion.so/s", isAvailable: true },
    };
    expect(isUnused(fromNotion)).toBe(true);
    expect(isUnused(current)).toBe(false);
    expect(isUnused({ ...fromNotion, count: 1 })).toBe(false);
    expect(isUnused({ ...fromNotion, goal: "Ship it" })).toBe(false);
    // The user has to decide what it becomes
    const gone = { ...fromNotion.notion, isAvailable: false };
    expect(isUnused({ ...fromNotion, notion: gone })).toBe(false);
  });
});

describe("nextSprint", () => {
  it("skips those that ended too", () => {
    expect(nextSprint(all, older, TODAY)).toBe(current);
    expect(nextSprint(all, ended, "2027-01-16")).toBe(upcoming);
  });

  it("finds none after the last one", () => {
    expect(nextSprint(all, upcoming, "2027-02-01")).toBeUndefined();
    expect(nextSprint([ended], ended, TODAY)).toBeUndefined();
  });
});

describe("unfinishedSprint", () => {
  it("is about the last ended sprint only", () => {
    expect(unfinishedSprint(all, TODAY)).toBe(ended);
    const done = { ...ended, leftCount: 0 };
    expect(unfinishedSprint([older, done], TODAY)).toBeUndefined();
    expect(unfinishedSprint([current], TODAY)).toBeUndefined();
  });
});

describe("nextToSync", () => {
  const linked = (it: Sprint, syncTickets = false): Sprint => ({
    ...it,
    syncTickets,
    notion: { url: "https://notion.so/s", isAvailable: true },
  });
  const synced = linked(current, true);
  const next = linked(upcoming);

  it("is the next one from the last day of a synced one", () => {
    const sprints = [ended, synced, next];
    expect(nextToSync(sprints, "2027-01-14")).toBeUndefined();
    const expected = { from: synced, to: next };
    expect(nextToSync(sprints, TODAY)).toEqual(expected);
    expect(nextToSync(sprints, "2027-01-20")).toEqual(expected);
    // Over too
    expect(nextToSync(sprints, "2027-02-01")).toBeUndefined();
  });

  it("is none without a synced one, nor once the next one is", () => {
    expect(nextToSync([linked(current), next], TODAY)).toBeUndefined();
    expect(nextToSync([synced, linked(upcoming, true)], TODAY)).toBeUndefined();
  });

  it("skips those of the user", () => {
    const own = { ...upcoming, id: "own" as Sprint["id"] };
    expect(nextToSync([synced, own, next], TODAY)?.to).toBe(next);
    expect(nextToSync([synced, own], TODAY)).toBeUndefined();
  });
});

describe("sprintOptions", () => {
  it("leaves out the ended ones, unless selected", () => {
    expect(sprintOptions(all, null, TODAY)).toEqual([current, upcoming]);
    expect(sprintOptions(all, older.id, TODAY)).toEqual([
      older,
      current,
      upcoming,
    ]);
  });
});

describe("suggestSprint", () => {
  it("follows the last one", () => {
    expect(suggestSprint(all, TODAY)).toEqual({
      name: "Sprint 5",
      goal: null,
      startDay: "2027-01-30",
      endDay: "2027-02-12",
    });
  });

  it("starts today when there's none, or none lately", () => {
    expect(suggestSprint([], TODAY)).toMatchObject({
      name: "Sprint 1",
      startDay: TODAY,
      endDay: "2027-01-28",
    });
    expect(suggestSprint([older], TODAY).startDay).toBe(TODAY);
  });

  it("leaves the name to the user when the last one isn't numbered", () => {
    const named = { ...current, name: "Winter" };
    expect(suggestSprint([named], TODAY).name).toBe("");
  });
});

describe("endAfterMove", () => {
  it("keeps the length of the sprint", () => {
    expect(endAfterMove(current, "2027-03-22")).toBe("2027-04-02");
  });

  it("never ends before the start", () => {
    const reversed = { startDay: "2027-01-10", endDay: "2027-01-04" };
    expect(endAfterMove(reversed, "2027-02-01")).toBe("2027-02-01");
  });
});
