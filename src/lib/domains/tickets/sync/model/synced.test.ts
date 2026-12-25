import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import type { TicketLink } from "../../links/model/types";
import { heldOf, isSprintLocked } from "./synced";

describe("isSprintLocked", () => {
  const ticket = (isPlaced: boolean) => ({
    notion: {
      pageId: "p",
      decides: { progress: true, estimate: false },
      isPlaced,
    },
  });

  it("is until the end of a sprint that comes from Notion", () => {
    expect(isSprintLocked(ticket(true), "2026-12-23", "2026-12-23")).toBe(true);
    expect(isSprintLocked(ticket(true), "2026-12-23", "2026-12-24")).toBe(
      false,
    );
  });

  it("isn't for a sprint that the user picked, nor a deleted one", () => {
    expect(isSprintLocked(ticket(false), "2026-12-23", "2026-12-22")).toBe(
      false,
    );
    expect(isSprintLocked({}, "2026-12-23", "2026-12-22")).toBe(false);
    expect(isSprintLocked(ticket(true), undefined, "2026-12-22")).toBe(false);
  });
});

describe("heldOf", () => {
  const notion = {
    pageId: "p",
    decides: { progress: true, estimate: false },
    isPlaced: true,
  };
  const link = (id: string, personIds?: string[]): TicketLink => ({
    id: id as UUID,
    ticketId: "t" as UUID,
    createdAt: new Date(0),
    kind: "notion",
    url: "https://www.notion.so/p",
    label: "p",
    notion: { id },
    snapshot: {
      type: "notion_page",
      title: "",
      assignees: [],
      tags: [],
      lastEditedAt: new Date(0),
      inTrash: false,
      ...(personIds && { synced: { personIds } }),
    },
  });

  it("tells the people of the page of a synced ticket, not of the others that it links", () => {
    const links = [link("other", ["u2"]), link("p", ["u1"])];
    expect(heldOf({ notion, links, assignee: "mona" })).toEqual({
      assignee: "mona",
      isSynced: true,
      people: ["u1"],
    });
    expect(heldOf({ links, assignee: null })).toEqual({
      assignee: null,
      isSynced: false,
      people: null,
    });
  });

  it("knows nobody from having nobody", () => {
    const held = (...links: TicketLink[]) =>
      heldOf({ notion, links, assignee: null }).people;
    expect(held(link("p", []))).toEqual([]);
    expect(held(link("p"))).toBeNull();
    expect(held()).toBeNull();
  });
});
