import { describe, expect, it } from "vitest";
import {
  byState,
  describeChange,
  describePull,
  needsAttention,
} from "./changes";
import type { PreviewedChange } from "./types";

const previewed = (
  change: PreviewedChange["change"],
  state: PreviewedChange["state"] = "toPush",
): PreviewedChange => ({ path: "p", kind: "ticket", name: "A", change, state });

describe("describeChange", () => {
  it("tells what becomes of the item, and which fields changed", () => {
    expect(describeChange(previewed({ kind: "added" }))).toBe("New ticket");
    expect(describeChange(previewed({ kind: "deleted" }))).toBe(
      "Deleted ticket",
    );
    expect(
      describeChange(previewed({ kind: "edited", fields: ["title", "tags"] })),
    ).toBe("Edited ticket: title, tags");
    expect(describeChange(previewed({ kind: "edited", fields: [] }))).toBe(
      "Edited ticket",
    );
  });
});

describe("byState", () => {
  it("keeps the order within each state", () => {
    const [a, b, c] = [
      previewed({ kind: "added" }, "inReview"),
      previewed({ kind: "added" }, "toPush"),
      previewed({ kind: "deleted" }, "inReview"),
    ];
    expect(byState([a, b, c])).toEqual({
      toPush: [b],
      inReview: [a, c],
      undone: [],
    });
  });
});

describe("describePull", () => {
  it("tells when nothing changed", () => {
    expect(describePull({ changed: 0, conflicts: 0 })).toBe(
      "Already up to date with your team",
    );
    expect(describePull({ changed: 1, conflicts: 0 })).toBe(
      "Pulled 1 changed item from your team",
    );
  });
});

describe("needsAttention", () => {
  const status = { proposal: null, incorrect: [] };
  const proposal = { url: "", isOutdated: false };

  it("is about closed pull requests and incorrect files", () => {
    expect(needsAttention(status)).toBe(false);
    expect(needsAttention(null)).toBe(false);
    expect(
      needsAttention({ ...status, proposal: { ...proposal, state: "open" } }),
    ).toBe(false);
    expect(
      needsAttention({ ...status, proposal: { ...proposal, state: "closed" } }),
    ).toBe(true);
    expect(
      needsAttention({ ...status, incorrect: [{ path: "a", cause: "b" }] }),
    ).toBe(true);
  });
});
