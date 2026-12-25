import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";

import type { Tag } from "#domains/tags";
import { createTicketSearch, filterTickets } from "./search";
import type { Ticket } from "./types";

const DATE = new Date("2026-10-01T00:00:00Z");

const tag = (id: string, name: string): Tag => ({
  id: id as UUID,
  name,
  color: "#ec4899",
  createdAt: DATE,
  updatedAt: DATE,
  deletedAt: null,
});

const ticket = (
  id: string,
  title: string,
  {
    tagIds = [],
    description = null,
  }: { tagIds?: string[]; description?: string | null } = {},
): Ticket => ({
  id: id as UUID,
  day: "2026-10-01",
  sprintId: null,
  chantierId: null,
  assignee: null,
  title,
  description,
  estimate: null,
  completedAt: null,
  deletedAt: null,
  startedAt: null,
  completed: false,
  position: id,
  createdAt: DATE,
  updatedAt: DATE,
  urgent: false,
  tagIds: tagIds as UUID[],
  links: [],
});

const TAGS = [tag("work", "work"), tag("urgent", "urgent")];
const TICKETS = [
  ticket("report", "Write the quarterly report for the board", {
    tagIds: ["work", "urgent"],
  }),
  ticket("bank", "Call the bank", { description: "About the mortgage" }),
  ticket("milk", "Buy milk"),
  ticket("event", "Préparer l'événement"),
  ticket("cafe", "Cafe with Sam", { tagIds: ["work"] }),
];

const search = (query: string, tickets = TICKETS, tags = TAGS) => {
  const matches = createTicketSearch(tickets, tags)(query);
  return matches && [...matches.keys()];
};

describe("createTicketSearch", () => {
  it.each(["", "   "])("doesn't filter for the blank query %j", (query) => {
    expect(search(query)).toBeNull();
  });

  it.each([
    ["report", "an exact word"],
    ["repport", "a typo"],
    ["board", "a word at the end of a long title"],
    ["QUARTERLY", "another case"],
  ])("finds a title by %j (%s)", (query) => {
    expect(search(query)).toEqual(["report"]);
  });

  it("finds nothing for unrelated words", () => {
    expect(search("dentist")).toEqual([]);
  });

  it("doesn't take a word for a similar one", () => {
    // "reparer" is two letters away from "report"
    expect(search("report")).not.toContain("event");
  });

  it.each([
    ["evenement", "event"],
    ["café", "cafe"],
  ])("ignores diacritics: %j finds %j", (query, expected) => {
    expect(search(query)).toEqual([expected]);
  });

  it("finds tickets by the names of their tags", () => {
    expect(search("urgent")).toEqual(["report"]);
  });

  it("finds tags by their current name", () => {
    const renamed = [tag("work", "office"), tag("urgent", "urgent")];
    expect(search("office", TICKETS, renamed)?.sort()).toEqual([
      "cafe",
      "report",
    ]);
    expect(search("work", TICKETS, renamed)).toEqual([]);
  });

  it("finds tickets by their description", () => {
    expect(search("mortgage")).toEqual(["bank"]);
  });

  it("gives the ranges of the title matching the query", () => {
    const matches = createTicketSearch(TICKETS, TAGS)("milk");
    expect(matches?.get("milk" as UUID)?.titleRanges).toEqual([[4, 7]]);
  });

  it("gives no title ranges when only another field matches", () => {
    const matches = createTicketSearch(TICKETS, TAGS)("mortgage");
    expect(matches?.get("bank" as UUID)?.titleRanges).toEqual([]);
  });
});

describe("filterTickets", () => {
  it("keeps all the tickets without a search", () => {
    expect(filterTickets(TICKETS, null)).toBe(TICKETS);
  });

  it("keeps the matching tickets, in their own order", () => {
    // Listed best match first by the search
    const matches = createTicketSearch(TICKETS, TAGS)("work");
    expect(filterTickets(TICKETS, matches).map(({ id }) => id)).toEqual([
      "report",
      "cafe",
    ]);
  });
});
