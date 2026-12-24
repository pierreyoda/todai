import { describe, expect, it } from "vitest";
import { progressAmong } from "#domains/planning";
import { status, synced, ticket } from "./fixtures";
import { createWeighing, isMine } from "./people";

describe("isMine", () => {
  const notion = {
    pageId: "p",
    decides: { progress: true, estimate: false },
    isPlaced: true,
  };

  it("is for the regular tickets, and those synced of the user", () => {
    const myIds = new Set(["a"]);
    expect(isMine(ticket("a", { notion }), myIds)).toBe(true);
    expect(isMine(ticket("b", { notion }), myIds)).toBe(false);
    expect(isMine(ticket("c"), myIds)).toBe(true);
  });
});

describe("createWeighing", () => {
  const statuses = [
    status("STABLE", { isAlmostDone: true }),
    status("Doing"),
    status("PROD", { isFinished: true }),
  ];
  const startedAt = new Date(0);

  it("counts each ticket once", () => {
    const tickets = [
      synced("a", "PROD", { completed: true, startedAt }),
      synced("b", "STABLE", { completed: true }),
      synced("c", "STABLE", { startedAt }),
      synced("d", "STABLE"),
      synced("e", "Doing", { startedAt }),
      synced("f", "Later"),
      synced("g"),
      ticket("h", { startedAt }),
      ticket("i"),
    ];
    expect(progressAmong(tickets, createWeighing(statuses))).toMatchObject({
      count: 9,
      completedCount: 2,
      almostDoneCount: 2,
      startedCount: 2,
    });
  });

  it("tells the state of each one", () => {
    const { stateOf } = createWeighing(statuses);
    expect(stateOf(synced("a", "STABLE", { completed: true }))).toBe(
      "completed",
    );
    expect(stateOf(synced("b", "STABLE", { startedAt }))).toBe("almostDone");
    expect(stateOf(ticket("c", { startedAt }))).toBe("started");
    expect(stateOf(synced("d", "Later"))).toBe("left");
  });

  it("has none almost done without their statuses", () => {
    const { stateOf } = createWeighing([]);
    expect(stateOf(synced("a", "STABLE", { startedAt }))).toBe("started");
  });

  it("weighs a ticket by its points only", () => {
    const { weightOf } = createWeighing(statuses);
    const estimated = (unit: "minutes" | "points") =>
      ticket("a", { estimate: { unit, value: 8 } });
    expect(weightOf(estimated("points"))).toBe(8);
    expect(weightOf(estimated("minutes"))).toBeNull();
    expect(weightOf(ticket("a"))).toBeNull();
  });
});
