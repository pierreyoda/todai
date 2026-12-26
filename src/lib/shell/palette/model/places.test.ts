import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import type { Ticket } from "#domains/tickets";
import { placeOf } from "./places";

const SPRINT = "sprint" as UUID;
const CHANTIER = "chantier" as UUID;
const KNOWN = {
  today: "2026-12-16",
  sprints: [{ id: SPRINT }],
  chantiers: [{ id: CHANTIER }],
};

const place = (values: Partial<Ticket>) =>
  placeOf(
    {
      sprintId: null,
      chantierId: null,
      day: null,
      completed: false,
      ...values,
    } as Ticket,
    KNOWN,
  );

describe("placeOf", () => {
  it("prefers the sprint, then the chantier, then the day", () => {
    const day = "2026-12-16";
    expect(place({ sprintId: SPRINT, chantierId: CHANTIER, day })).toEqual({
      kind: "sprint",
      id: SPRINT,
    });
    expect(place({ chantierId: CHANTIER, day })).toEqual({
      kind: "chantier",
      id: CHANTIER,
    });
    expect(place({ day })).toEqual({ kind: "day", day });
  });

  it("ignores a deleted sprint and a deleted chantier", () => {
    const deleted = "deleted" as UUID;
    expect(place({ sprintId: deleted, chantierId: CHANTIER })?.kind).toBe(
      "chantier",
    );
    expect(place({ sprintId: deleted, chantierId: deleted })?.kind).toBe(
      "backlog",
    );
  });

  it("only finds in the calendar the months that it shows", () => {
    expect(place({ day: "2026-10-02" })).toEqual({
      kind: "calendar",
      day: "2026-10-02",
    });
    expect(place({ day: "2026-12-31" })?.kind).toBe("calendar");
    expect(place({ day: "2027-01-01" })).toBeUndefined();
  });

  it("finds no page for a completed ticket that isn't planned", () => {
    expect(place({})?.kind).toBe("backlog");
    expect(place({ completed: true })).toBeUndefined();
  });
});
