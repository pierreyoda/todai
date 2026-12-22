import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import { countLinked, keyOf, pickAll, togglePicked } from "./linked";
import type { LinkedTicket } from "./types";

const ticket = (id: string, pageId: string): LinkedTicket => ({
  id: id as UUID,
  title: id,
  completed: false,
  chantierId: null,
  pageId,
  pageTitle: id,
  isPageFinished: false,
});
/** `b` links to two pages, one of them as `a` does. */
const linked = [
  ticket("a", "p1"),
  ticket("b", "p1"),
  ticket("b", "p2"),
  ticket("c", "p3"),
];
const pick = (id: string, pageId: string) => ({ id: id as UUID, pageId });

describe("togglePicked", () => {
  it("picks a ticket, instead of the other one of its page", () => {
    const picked = [pick("a", "p1"), pick("c", "p3")];
    expect(togglePicked(picked, linked[1])).toEqual([
      pick("c", "p3"),
      pick("b", "p1"),
    ]);
  });

  it("picks a page of a ticket, instead of its other one", () => {
    expect(togglePicked([pick("b", "p1")], linked[2])).toEqual([
      pick("b", "p2"),
    ]);
  });

  it("leaves out a ticket that's picked", () => {
    const picked = [pick("a", "p1"), pick("c", "p3")];
    expect(togglePicked(picked, linked[0])).toEqual([pick("c", "p3")]);
  });
});

describe("pickAll", () => {
  it("picks one ticket for each page, and one page for each ticket", () => {
    expect(pickAll(linked)).toEqual([
      pick("a", "p1"),
      pick("b", "p2"),
      pick("c", "p3"),
    ]);
    expect(pickAll(linked.slice(1))).toEqual([
      pick("b", "p1"),
      pick("c", "p3"),
    ]);
  });
});

describe("a ticket that links to two pages", () => {
  it("is counted once, and has a key for each", () => {
    expect(countLinked(linked)).toBe(3);
    expect(new Set(linked.map(keyOf)).size).toBe(4);
  });
});
