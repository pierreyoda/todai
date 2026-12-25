import { describe, expect, it } from "vitest";
import type { TeamPerson } from "#domains/people";
import { pageOf, person, ticket } from "./fixtures";
import { findGap } from "./gaps";
import { createRecap } from "./recap";
import type { RecapTicket } from "./types";

const notion = { url: "https://www.notion.so/s", isAvailable: true };
const synced = { notion, syncTickets: true };
const people = [person("Mona", "mona", true)];
const unread = { url: null, people: null };

const gapOf = (
  tickets: RecapTicket[],
  values: Partial<Parameters<typeof findGap>[0]> & {
    among?: TeamPerson[];
  } = {},
) => {
  const { among = people, ...rest } = values;
  return findGap({
    sprint: synced,
    recap: createRecap(tickets, among, true),
    hasSynced: true,
    isConnected: true,
    hasPeopleColumn: true,
    ...rest,
  });
};

describe("findGap", () => {
  it("asks for people first", () => {
    const missing = { sprint: undefined, hasSynced: false, isConnected: false };
    expect(gapOf([], { among: [], ...missing })).toBe("people");
    expect(gapOf([ticket("a")], { among: [] })).toBe("people");
  });

  it("asks for synced tickets, then for a sprint", () => {
    expect(gapOf([], { hasSynced: false })).toBe("syncedTickets");
    expect(gapOf([], { hasSynced: false, sprint: undefined })).toBe(
      "syncedTickets",
    );
    expect(gapOf([], { sprint: undefined })).toBe("sprint");
  });

  it("offers to sync a sprint of Notion", () => {
    const sprint = { notion, syncTickets: false };
    expect(gapOf([], { sprint })).toBe("sprintSync");
    expect(gapOf([], { sprint, isConnected: false })).toBe("connection");
    // Its regular tickets are shown
    expect(gapOf([ticket("a")], { sprint })).toBeNull();
    expect(
      gapOf([], {
        sprint: { ...sprint, notion: { ...notion, isAvailable: false } },
      }),
    ).toBeNull();
  });

  it("shows a sprint without tickets, once synced or only in todai", () => {
    expect(gapOf([])).toBeNull();
    expect(
      gapOf([], { sprint: { notion: null, syncTickets: false } }),
    ).toBeNull();
  });

  it("asks to connect Notion if nobody is known without it", () => {
    const tickets = [ticket("a", { page: unread })];
    expect(gapOf(tickets, { isConnected: false })).toBe("connection");
    expect(gapOf(tickets)).toBeNull();
    const more = [...tickets, ticket("b", { page: pageOf("Mona") })];
    expect(gapOf(more, { isConnected: false })).toBeNull();
  });

  it("tells that no column gives the people", () => {
    const tickets = [ticket("a", { page: pageOf() })];
    expect(gapOf(tickets, { hasPeopleColumn: false })).toBe("peopleColumn");
    expect(gapOf(tickets)).toBeNull();
    // Someone has one in todai
    const more = [...tickets, ticket("b", { assignee: "mona" })];
    expect(gapOf(more, { hasPeopleColumn: false })).toBeNull();
  });
});
