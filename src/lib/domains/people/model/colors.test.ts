import { describe, expect, it } from "vitest";
import { PERSON_HUES, spreadHues } from "./colors";

/** IDs as Notion's, all alike but for their end. */
const idsOf = (count: number, from = 0) =>
  Array.from(
    { length: count },
    (_, index) =>
      `8f0c1f8e-2a53-4a5e-9a0e-6f1f5a0f${(from + index).toString(16).padStart(4, "0")}`,
  );
const teams = Array.from({ length: 50 }, (_, team) => team * 40);

describe("spreadHues", () => {
  it("gives everyone their own color, as long as there are enough", () => {
    for (const from of teams)
      for (let count = 0; count <= PERSON_HUES.length; count++) {
        const hues = spreadHues(idsOf(count, from));
        expect(hues.size).toBe(count);
        expect(new Set(hues.values()).size).toBe(count);
      }
  });

  it("keeps the closest colors for large teams", () => {
    for (const from of teams) {
      const hues = [...spreadHues(idsOf(8, from)).values()];
      expect(hues).not.toContain("teal");
      expect(hues).not.toContain("lime");
    }
  });

  it("shares the colors evenly between more people", () => {
    const hues = spreadHues(idsOf(35));
    expect(hues.size).toBe(35);
    const counts = [...Map.groupBy(hues.values(), (hue) => hue).values()];
    expect(counts).toHaveLength(PERSON_HUES.length);
    for (const { length } of counts) expect([3, 4]).toContain(length);
  });

  it("doesn't depend on the order, nor on how Notion writes an ID", () => {
    const ids = idsOf(9);
    const hues = spreadHues(ids);
    expect(new Map(spreadHues(ids.toReversed()))).toEqual(hues);
    const plain = spreadHues(
      ids.map((id) => id.replaceAll("-", "").toUpperCase()),
    );
    expect([...plain.values()].toSorted()).toEqual(
      [...hues.values()].toSorted(),
    );
    for (const [id, hue] of hues)
      expect(plain.get(id.replaceAll("-", "").toUpperCase())).toBe(hue);
  });

  it("changes few colors when someone comes", () => {
    let changed = 0;
    for (const from of teams) {
      const ids = idsOf(7, from);
      const before = spreadHues(ids.slice(1));
      const after = spreadHues(ids);
      changed += [...before].filter(
        ([id, hue]) => after.get(id) !== hue,
      ).length;
    }
    // Of the 6 others, on average
    expect(changed / teams.length).toBeLessThan(1);
  });
});
