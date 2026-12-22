import { describe, expect, it } from "vitest";
import { isMine, progressOf } from "./people";
import type { Ticket } from "./types";

describe("isMine", () => {
  const synced = {
    pageId: "p",
    decides: { progress: true, estimate: false },
    isPlaced: true,
  };
  const ticket = (id: string, notion?: Ticket["notion"]) =>
    ({ id, notion }) as Ticket;

  it("is for the regular tickets, and those synced of the user", () => {
    const myIds = new Set(["a"]);
    expect(isMine(ticket("a", synced), myIds)).toBe(true);
    expect(isMine(ticket("b", synced), myIds)).toBe(false);
    expect(isMine(ticket("c"), myIds)).toBe(true);
  });
});

describe("progressOf", () => {
  it("counts the completed ones", () => {
    expect(progressOf([{ completed: true }, { completed: false }])).toEqual({
      count: 2,
      completedCount: 1,
    });
    expect(progressOf([])).toEqual({ count: 0, completedCount: 0 });
  });
});
