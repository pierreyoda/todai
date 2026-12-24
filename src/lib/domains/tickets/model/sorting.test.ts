import { describe, expect, it } from "vitest";
import { status, synced, ticket } from "./fixtures";
import { sortTickets, withoutHidden } from "./sorting";
import type { Ticket } from "./types";

const titlesOf = (tickets: readonly Ticket[]) =>
  tickets.map(({ title }) => title);

describe("sortTickets", () => {
  it("keeps the order of the workspace by default", () => {
    const tickets = [ticket("b"), ticket("a")];
    expect(sortTickets(tickets, "manual", [])).toBe(tickets);
  });

  it("sorts by title, with numbers as such and whatever the case and accents", () => {
    const tickets = ["Ticket 10", "étude", "ticket 2", "Zoo", "Eté", "audit"];
    const sorted = sortTickets(
      tickets.map((title) => ticket(title)),
      "title",
      [],
    );
    expect(titlesOf(sorted)).toEqual([
      "audit",
      "Eté",
      "étude",
      "ticket 2",
      "Ticket 10",
      "Zoo",
    ]);
  });

  it("sorts by status in the given order, keeping the one of the workspace within each", () => {
    const tickets = [
      synced("1", "To do"),
      synced("2", "In review"),
      synced("3", "To do"),
      synced("4", "In review"),
    ];
    const statuses = [status("In review"), status("To do")];
    expect(titlesOf(sortTickets(tickets, "status", statuses))).toEqual([
      "2",
      "4",
      "1",
      "3",
    ]);
  });

  it("puts those without a known status last, by column of the board", () => {
    const tickets = [
      ticket("doing", { startedAt: new Date(0) }),
      synced("no status"),
      synced("unknown", "Renamed"),
      ticket("urgent", { urgent: true }),
      synced("known", "To do"),
    ];
    expect(titlesOf(sortTickets(tickets, "status", [status("To do")]))).toEqual(
      ["known", "no status", "unknown", "urgent", "doing"],
    );
  });

  it("leaves the tickets given as they are", () => {
    const tickets = [ticket("b"), ticket("a")];
    sortTickets(tickets, "title", []);
    expect(titlesOf(tickets)).toEqual(["b", "a"]);
  });
});

describe("withoutHidden", () => {
  it("leaves out only the tickets with a hidden status", () => {
    const tickets = [
      synced("1", "Blocked"),
      synced("2", "To do"),
      synced("3"),
      ticket("4"),
    ];
    const statuses = [status("Blocked", { isHidden: true }), status("To do")];
    expect(titlesOf(withoutHidden(tickets, statuses))).toEqual(["2", "3", "4"]);
    expect(withoutHidden(tickets, [status("Blocked")])).toBe(tickets);
  });
});
