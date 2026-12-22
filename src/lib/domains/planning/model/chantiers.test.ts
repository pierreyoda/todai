import { describe, expect, it } from "vitest";
import { chantierOptions, chantiersByState } from "./chantiers";
import type { Chantier } from "./types";

const chantier = (name: string, completedAt: Date | null): Chantier => ({
  id: name as Chantier["id"],
  name,
  description: null,
  color: "#3B82F6",
  completedAt,
  count: 0,
  completedCount: 0,
});
const active = chantier("Active", null);
const completed = chantier("Completed", new Date(0));
const old = chantier("Old", new Date(0));

describe("chantiersByState", () => {
  it("tells the completed ones apart", () => {
    expect(chantiersByState([active, completed])).toEqual({
      active: [active],
      completed: [completed],
    });
  });
});

describe("chantierOptions", () => {
  it("leaves out the completed ones, unless selected", () => {
    const all = [active, completed, old];
    expect(chantierOptions(all, null)).toEqual([active]);
    expect(chantierOptions(all, completed.id)).toEqual([active, completed]);
  });
});
