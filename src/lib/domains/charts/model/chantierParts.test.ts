import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import type { Chantier } from "#domains/planning";
import { chantierParts } from "./chantierParts";
import { at, chart, completed, ticket } from "./fixtures";
import { createScope } from "./scope";
import type { ChartTicket } from "./types";

const chantiers = (count: number): Chantier[] =>
  Array.from({ length: count }, (_, index) => ({
    id: `c${index + 1}` as UUID,
    name: `Chantier ${index + 1}`,
    description: null,
    color: "#ff0000",
    count: 0,
    completedCount: 0,
    almostDoneCount: 0,
    startedCount: 0,
    cancelledCount: 0,
    weights: [],
    completedAt: null,
    notion: null,
    fromSprint: false,
    isDismissed: false,
  }));

const of = (chantier: number, weight: number | null, values = {}) =>
  ticket({ chantierId: `c${chantier}` as UUID, weight, ...values });

const partsOf = (tickets: ChartTicket[], count = 12) =>
  chantierParts(
    createScope(chart(tickets), at("2026-12-16")),
    chantiers(count),
  );
const sizes = (tickets: ChartTicket[], count?: number) =>
  partsOf(tickets, count).rows.map((it) => [it.label, it.size]);

describe("chantierParts", () => {
  it("has the largest first, then those without a chantier", () => {
    const tickets = [
      of(1, 3),
      of(2, 5),
      completed(at("2026-12-10"), { chantierId: "c2" as UUID, weight: 1 }),
      ticket({ weight: 20 }),
      // Deleted
      of(9, 1),
      of(1, 50, { state: "cancelled" }),
      of(1, 50, { isHere: false }),
    ];
    const { rows, summary } = partsOf(tickets, 2);
    expect(rows.map((it) => [it.label, it.size])).toEqual([
      ["Chantier 2", 6],
      ["Chantier 1", 3],
      ["No chantier", 21],
    ]);
    expect(rows[0]?.progress).toMatchObject({ count: 2, completedCount: 1 });
    expect(summary).toBe("3 tickets in 2 chantiers");
  });

  it("weighs a ticket without a weight as in the whole sprint", () => {
    expect(sizes([of(1, null), of(2, 8), of(2, 8)])).toEqual([
      ["Chantier 2", 16],
      ["Chantier 1", 8],
    ]);
  });

  it("puts the smallest ones together", () => {
    const tickets = Array.from({ length: 11 }, (_, index) =>
      of(index + 1, 20 - index),
    );
    const rows = sizes(tickets);
    expect(rows).toHaveLength(9);
    expect(rows.at(-1)).toEqual(["3 other chantiers", 33]);
    // Not a single one
    expect(sizes(tickets.slice(0, 9)).at(-1)).toEqual(["Chantier 9", 12]);
  });

  it("tells that no ticket has one", () => {
    expect(partsOf([ticket()]).summary).toBe("No ticket has a chantier");
  });
});
