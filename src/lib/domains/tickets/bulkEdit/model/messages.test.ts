import { describe, expect, it } from "vitest";
import type { Sprint } from "#domains/planning";
import type { Choice } from "./changes";
import {
  describeCompletion,
  describeLeaves,
  describeOutcome,
} from "./messages";
import type { ChangeOutcome } from "./types";

const option = {
  column: { id: "st", name: "Status" },
  to: { id: "ready", name: "Ready", color: "blue" },
} as const;
const sprint = (name: string, syncTickets: boolean) => ({
  to: { name, syncTickets } as Sprint,
  isSingle: false,
});
const NEXT = sprint("Sprint 44", false);

it("tells what the changes complete or reopen", () => {
  expect(describeCompletion({ completes: 0, reopens: 0 })).toBeNull();
  expect(describeCompletion({ completes: 2, reopens: 0 })).toBe(
    "This also completes 2 tickets in todai",
  );
  expect(describeCompletion({ completes: 0, reopens: 1 })).toBe(
    "This also reopens 1 ticket in todai",
  );
});

it("tells how many tickets can leave todai, and why", () => {
  expect(describeLeaves({ leaves: 0, sprint: NEXT })).toBeNull();
  expect(describeLeaves({ leaves: 2, sprint: NEXT })).toBe(
    "2 tickets can leave todai: the tickets of Sprint 44 aren't synced",
  );
  expect(describeLeaves({ leaves: 1, sprint: sprint("Sprint 43", true) })).toBe(
    "1 ticket can leave todai: Sprint 43 may not sync the tickets of their team",
  );
  expect(describeLeaves({ leaves: 1, sprint: { ...NEXT, to: null } })).toBe(
    "1 ticket can leave todai: only their sprint keeps them there",
  );
});

describe("describeOutcome", () => {
  const describeIt = (outcome: ChangeOutcome, choice: Choice = { option }) =>
    describeOutcome(outcome, choice);

  it("has nothing to tell about a ticket that has the option", () => {
    expect(describeIt({ kind: "updated" })).toBeNull();
    expect(describeIt({ kind: "unchanged" })).toBeNull();
  });

  it("tells why a ticket was left as is", () => {
    const current = { id: "q", name: "QA", color: "red" } as const;
    expect(describeIt({ kind: "changed", current })).toBe(
      "Changed in Notion meanwhile, to QA: left as is",
    );
    expect(describeIt({ kind: "changed", current: null })).toBe(
      "Emptied in Notion meanwhile: left as is",
    );
  });

  it("tells why the sprints of a ticket were left as they are", () => {
    expect(describeIt({ kind: "moved", sprints: ["Sprint 44"] })).toBe(
      "Moved in Notion meanwhile, to Sprint 44: left as is",
    );
    expect(describeIt({ kind: "moved", sprints: [] })).toBe(
      "Taken out of its sprint in Notion meanwhile: left as is",
    );
    expect(describeIt({ kind: "too_many_sprints" })).toMatch("more than 25");
  });

  it("only blames what was asked for", () => {
    const missing = { kind: "missing" } as const;
    expect(describeIt(missing)).toMatch(/^This status isn't/);
    expect(describeIt(missing, { sprint: NEXT })).toMatch(/^This sprint,/);
    expect(describeIt(missing, { option, sprint: NEXT })).toMatch(
      "status or this sprint",
    );
  });

  it("doesn't tell that a ticket is unchanged without knowing it", () => {
    const offline = { kind: "problem", problem: { kind: "offline" } } as const;
    expect(describeIt({ ...offline, isUnsure: false })).toBe(
      "Notion could not be reached",
    );
    expect(describeIt({ ...offline, isUnsure: true })).toBe(
      "Notion didn't answer: it may be changed. Try again to know",
    );
  });
});
