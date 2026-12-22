import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import { pickAll, togglePicked } from "./linked";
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
const linked = [ticket("a", "p1"), ticket("b", "p1"), ticket("c", "p2")];

describe("togglePicked", () => {
  it("picks a ticket, instead of the other one of its page", () => {
    expect(togglePicked(["a", "c"], linked[1], linked)).toEqual(["c", "b"]);
  });

  it("leaves out a ticket that's picked", () => {
    expect(togglePicked(["a", "c"], linked[0], linked)).toEqual(["c"]);
  });
});

describe("pickAll", () => {
  it("picks one ticket for each page", () => {
    expect(pickAll(linked)).toEqual(["a", "c"]);
  });
});
