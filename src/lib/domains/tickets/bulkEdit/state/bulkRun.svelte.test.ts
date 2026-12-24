import type { UUID } from "node:crypto";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { NotionOption } from "../../links/model/types";
import type { Ticket } from "../../model/types";
import type { ChangePlan } from "../model/changes";
import type { ChangeOutcome, TicketEdit } from "../model/types";
import { BulkRun } from "./bulkRun.svelte";

const option = (id: string): NotionOption => ({ id, name: id, color: "blue" });
const id = (name: string) => name as UUID;

const editOf = (name: string): TicketEdit => ({
  ticketId: id(name),
  option: {
    columnId: "st",
    expected: name === "empty" ? null : "doing",
    optionId: "ready",
  },
  sprint: null,
});

const plan = (...names: string[]): ChangePlan => ({
  option: { column: { id: "st", name: "Status" }, to: option("ready") },
  changes: names.map((name) => ({
    ticket: { id: id(name) } as Ticket,
    option: { from: name === "empty" ? null : option("doing") },
    sprints: null,
    edit: editOf(name),
  })),
  same: [],
  unknown: [],
  completes: 0,
  reopens: 0,
  leaves: 0,
  keepsEnded: false,
});

const updated: ChangeOutcome = { kind: "updated" };
const offline: ChangeOutcome = {
  kind: "problem",
  problem: { kind: "offline" },
  isUnsure: true,
};

/** A run whose tickets are answered with `outcomes`, in the order they're asked. */
const running = (names: string[], outcomes: (ChangeOutcome | Error)[]) => {
  const asked: TicketEdit[] = [];
  const run = new BulkRun(plan(...names), async (change) => {
    asked.push(change);
    const outcome = outcomes.shift();
    if (!outcome || outcome instanceof Error) throw outcome;
    return outcome;
  });
  return { run, asked, ids: () => asked.map(({ ticketId }) => ticketId) };
};

describe("BulkRun", () => {
  it("changes the tickets one at a time, from what the user saw", async () => {
    const { run, asked } = running(["a", "empty"], [updated, updated]);
    expect([run.hasStarted, run.toRetry]).toEqual([false, ["a", "empty"]]);
    const over = run.start();
    expect([run.isRunning, run.stateOf(id("a"))]).toEqual([true, "running"]);
    expect(run.stateOf(id("empty"))).toBe("waiting");
    await over;
    expect(asked).toEqual([editOf("a"), editOf("empty")]);
    expect(run.done).toEqual(["a", "empty"]);
    expect([run.isRunning, run.progress, run.total]).toEqual([false, 2, 2]);
  });

  it("doesn't try again those that would be left as is", async () => {
    const { run } = running(
      ["a", "b", "c"],
      [
        { kind: "moved", sprints: ["Sprint 44"] },
        { kind: "too_many_sprints" },
        updated,
      ],
    );
    await run.start();
    expect(run.toRetry).toEqual([]);
    expect(run.done).toEqual(["c"]);
  });

  it("goes on after a ticket that couldn't be changed, and only tries this one again", async () => {
    const { run, ids } = running(
      ["a", "b", "c", "d"],
      [
        updated,
        offline,
        { kind: "changed", current: option("qa") },
        updated,
        { kind: "unchanged" },
      ],
    );
    await run.start();
    expect(run.done).toEqual(["a", "d"]);
    expect(run.toRetry).toEqual(["b"]);
    await run.start();
    expect(ids()).toEqual(["a", "b", "c", "d", "b"]);
    expect([run.done, run.toRetry]).toEqual([["a", "b", "d"], []]);
    expect([run.progress, run.total]).toEqual([1, 1]);
  });

  it("stops after two failures in a row, or when the token has to be replaced", async () => {
    const lost = running(["a", "b", "c"], [offline, offline]);
    await lost.run.start();
    expect(lost.ids()).toEqual(["a", "b"]);
    expect(lost.run.stateOf(id("c"))).toBe("waiting");
    expect(lost.run.toRetry).toEqual(["a", "b", "c"]);

    const refused = running(
      ["a", "b"],
      [
        {
          kind: "problem",
          problem: { kind: "token_refused" },
          isUnsure: false,
        },
      ],
    );
    await refused.run.start();
    expect(refused.ids()).toEqual(["a"]);
  });

  it("keeps what an unexpected failure says", async () => {
    const { run } = running(["a"], [new Error("Database is locked")]);
    await run.start();
    expect(run.stateOf(id("a"))).toMatchObject({
      problem: { kind: "failed", message: "Database is locked" },
    });
    expect(run.isRunning).toBe(false);
  });

  it("ends the current ticket when stopped", async () => {
    const { run, ids } = running(["a", "b"], [updated, updated]);
    const over = run.start();
    run.stop();
    await over;
    expect([ids(), run.done, run.toRetry]).toEqual([["a"], ["a"], ["b"]]);
    expect(run.isStopping).toBe(false);
  });

  describe("when Notion asks to wait", () => {
    beforeEach(() => void vi.useFakeTimers({ now: 0 }));
    afterEach(() => void vi.useRealTimers());

    const limited = (seconds: number): ChangeOutcome => ({
      kind: "problem",
      problem: { kind: "rate_limited", resetAt: new Date(seconds * 1000) },
      isUnsure: false,
    });

    it("asks for the same ticket again afterwards", async () => {
      const { run, ids } = running(["a", "b"], [limited(60), updated, updated]);
      const over = run.start();
      await vi.advanceTimersByTimeAsync(59_000);
      expect(run.waitingUntil).toEqual(new Date(60_000));
      expect([ids(), run.stateOf(id("a"))]).toEqual([["a"], "waiting"]);
      await vi.advanceTimersByTimeAsync(2000);
      await over;
      expect(ids()).toEqual(["a", "a", "b"]);
      expect([run.waitingUntil, run.done]).toEqual([null, ["a", "b"]]);
    });

    it("can be stopped meanwhile", async () => {
      const { run, ids } = running(["a", "b"], [limited(600)]);
      const over = run.start();
      await vi.advanceTimersByTimeAsync(1000);
      run.stop();
      await vi.advanceTimersByTimeAsync(1000);
      await over;
      expect([ids(), run.toRetry]).toEqual([["a"], ["a", "b"]]);
    });
  });
});
