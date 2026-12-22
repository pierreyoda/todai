import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";

import { planningOf, scopeOf } from "./scopes";
import type { TicketScope } from "./types";

const id = "0194a0c0-0000-7000-8000-000000000001" as UUID;

describe("planningOf and scopeOf", () => {
  it.each<TicketScope>([
    { kind: "day", day: "2026-10-03" },
    { kind: "sprint", id },
    { kind: "chantier", id },
    { kind: "backlog" },
  ])(
    "plan a ticket created from the view $kind so that it shows there",
    (scope) => {
      const planned = {
        day: null,
        sprintId: null,
        chantierId: null,
        ...planningOf(scope),
      };
      expect(scopeOf(planned)).toEqual(scope);
    },
  );

  it("prefer the day of a ticket planned on several", () => {
    expect(
      scopeOf({ day: "2026-10-03", sprintId: id, chantierId: id }),
    ).toEqual({ kind: "day", day: "2026-10-03" });
  });
});
