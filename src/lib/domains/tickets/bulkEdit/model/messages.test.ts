import { describe, expect, it } from "vitest";
import { describeCompletion, describeOutcome } from "./messages";

it("tells what the changes complete or reopen", () => {
  expect(describeCompletion({ completes: 0, reopens: 0 })).toBeNull();
  expect(describeCompletion({ completes: 2, reopens: 0 })).toBe(
    "This also completes 2 tickets in todai",
  );
  expect(describeCompletion({ completes: 0, reopens: 1 })).toBe(
    "This also reopens 1 ticket in todai",
  );
});

describe("describeOutcome", () => {
  it("has nothing to tell about a ticket that has the option", () => {
    expect(describeOutcome({ kind: "updated" })).toBeNull();
    expect(describeOutcome({ kind: "unchanged" })).toBeNull();
  });

  it("tells why a ticket was left as is", () => {
    const current = { id: "q", name: "QA", color: "red" } as const;
    expect(describeOutcome({ kind: "changed", current })).toBe(
      "Changed in Notion meanwhile, to QA: left as is",
    );
    expect(describeOutcome({ kind: "changed", current: null })).toBe(
      "Emptied in Notion meanwhile: left as is",
    );
  });

  it("doesn't tell that a ticket is unchanged without knowing it", () => {
    const offline = { kind: "problem", problem: { kind: "offline" } } as const;
    expect(describeOutcome({ ...offline, isUnsure: false })).toBe(
      "Notion could not be reached",
    );
    expect(describeOutcome({ ...offline, isUnsure: true })).toBe(
      "Notion didn't answer: it may be changed. Try again to know",
    );
  });
});
