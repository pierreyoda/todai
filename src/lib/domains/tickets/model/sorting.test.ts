import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import type { TicketStatus } from "../sync/model/types";
import { sortTickets, withoutHidden } from "./sorting";
import type { Ticket } from "./types";

const ticket = (title: string, changes: Partial<Ticket> = {}): Ticket => ({
  id: title as UUID,
  day: null,
  sprintId: null,
  chantierId: null,
  assignee: null,
  title,
  completed: false,
  position: "a",
  createdAt: new Date(0),
  updatedAt: new Date(0),
  urgent: false,
  tagIds: [],
  links: [],
  ...changes,
});

/** A ticket synced with a page whose status is `status`, if it has one. */
const synced = (title: string, status?: string): Ticket =>
  ticket(title, {
    notion: {
      pageId: title,
      decides: { progress: true, estimate: false },
      isPlaced: false,
    },
    links: [
      {
        id: title as UUID,
        ticketId: title as UUID,
        createdAt: new Date(0),
        kind: "notion",
        url: `https://www.notion.so/${title}`,
        label: title,
        notion: { id: title },
        snapshot: {
          type: "notion_page",
          title,
          status: status ? { name: status, color: "blue" } : undefined,
          assignees: [],
          tags: [],
          lastEditedAt: new Date(0),
          inTrash: false,
        },
      },
    ],
  });

const status = (name: string, isHidden = false): TicketStatus => ({
  id: `id of ${name}`,
  name,
  color: "blue",
  isHidden,
});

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
    const statuses = [status("Blocked", true), status("To do")];
    expect(titlesOf(withoutHidden(tickets, statuses))).toEqual(["2", "3", "4"]);
    expect(withoutHidden(tickets, [status("Blocked")])).toBe(tickets);
  });
});
