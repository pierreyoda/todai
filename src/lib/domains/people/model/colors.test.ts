import { describe, expect, it } from "vitest";
import { hueOf } from "./colors";

/** IDs as Notion's, all alike but for their end. */
const ids = Array.from(
  { length: 700 },
  (_, index) =>
    `8f0c1f8e-2a53-4a5e-9a0e-6f1f5a0f${index.toString(16).padStart(4, "0")}`,
);

describe("hueOf", () => {
  it("only depends on the ID, however Notion writes it", () => {
    const [id = ""] = ids;
    expect(hueOf(id)).toBe(hueOf(id));
    expect(hueOf(id.replaceAll("-", "").toUpperCase())).toBe(hueOf(id));
  });

  it("gives the seven colors about as often", () => {
    const counts = Map.groupBy(ids, hueOf);
    expect(counts.size).toBe(7);
    for (const [, alike] of counts) {
      expect(alike.length).toBeGreaterThan(60);
      expect(alike.length).toBeLessThan(150);
    }
  });
});
