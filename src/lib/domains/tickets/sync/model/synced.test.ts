import { describe, expect, it } from "vitest";
import { isSprintLocked } from "./synced";

describe("isSprintLocked", () => {
  const ticket = (isPlaced: boolean) => ({
    notion: {
      pageId: "p",
      decides: { progress: true, estimate: false },
      isPlaced,
    },
  });

  it("is until the end of a sprint that comes from Notion", () => {
    expect(isSprintLocked(ticket(true), "2026-12-23", "2026-12-23")).toBe(true);
    expect(isSprintLocked(ticket(true), "2026-12-23", "2026-12-24")).toBe(
      false,
    );
  });

  it("isn't for a sprint that the user picked, nor a deleted one", () => {
    expect(isSprintLocked(ticket(false), "2026-12-23", "2026-12-22")).toBe(
      false,
    );
    expect(isSprintLocked({}, "2026-12-23", "2026-12-22")).toBe(false);
    expect(isSprintLocked(ticket(true), undefined, "2026-12-22")).toBe(false);
  });
});
