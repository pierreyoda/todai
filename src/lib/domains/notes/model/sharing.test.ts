import { describe, expect, it } from "vitest";
import { describeSharing } from "./sharing";

describe("describeSharing", () => {
  it("tells what the team can read, not only what the author chose", () => {
    const label = (shared: boolean, published: boolean) =>
      describeSharing({ shared, published }).label;
    expect(label(false, false)).toBe("Private");
    expect(label(true, false)).toBe("Shared by your next push");
    expect(label(true, true)).toBe("Shared with your team");
    expect(label(false, true)).toBe("Private after your next push");
  });
});
