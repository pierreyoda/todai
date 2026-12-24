import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import type { NotionColumn, NotionOption } from "../../links/model/types";
import type { Ticket } from "../../model/types";
import {
  describePeople,
  fitInBar,
  optionOf,
  planChanges,
  uniqueIdOf,
} from "./changes";

const option = (id: string): NotionOption => ({ id, name: id, color: "blue" });

/** A synced ticket with this `value` in the column "st": none told if `undefined`. */
const ticket = (
  id: string,
  value?: NotionColumn["value"],
  { completed = false, assignees = [] as string[] } = {},
) =>
  ({
    id: id as UUID,
    title: id,
    completed,
    notion: { pageId: `page-${id}` },
    links: [
      { label: "other", notion: { id: "other" } },
      {
        label: `TOD-${id}`,
        notion: { id: `page-${id}` },
        snapshot: {
          type: "notion_page",
          uniqueId: { prefix: "TOD", number: 1 },
          assignees,
          columns: value && [{ propertyId: "st", name: "Status", value }],
        },
      },
    ],
  }) as unknown as Ticket;

const status = (id: string | null): NotionColumn["value"] => ({
  kind: "status",
  option: id === null ? null : option(id),
});

const column = { id: "st", name: "Status" };
const completion = { statusColumn: column, finishedOptions: [{ id: "done" }] };

describe("optionOf", () => {
  it("tells an empty column from an unknown one", () => {
    expect(optionOf(ticket("a", status("doing")), "st")).toEqual(
      option("doing"),
    );
    expect(optionOf(ticket("a", status(null)), "st")).toBeNull();
    expect(optionOf(ticket("a", status("doing")), "other")).toBeUndefined();
    expect(optionOf(ticket("a"), "st")).toBeUndefined();
    const checkbox = { kind: "checkbox", checked: true } as const;
    expect(optionOf(ticket("a", checkbox), "st")).toBeUndefined();
    expect(optionOf({ notion: null, links: [] }, "st")).toBeUndefined();
  });
});

describe("planChanges", () => {
  it("sorts the tickets by what becomes of them", () => {
    const [a, b, c, d] = [
      ticket("a", status("doing")),
      ticket("b", status("ready")),
      ticket("c", status(null)),
      ticket("d"),
    ];
    const plan = planChanges([a, b, c, d], column, option("ready"), completion);
    expect(plan.changes).toEqual([
      { ticket: a, from: option("doing") },
      { ticket: c, from: null },
    ]);
    expect([plan.same, plan.unknown]).toEqual([[b], [d]]);
    expect([plan.completes, plan.reopens]).toEqual([0, 0]);
  });

  it("counts the tickets that it completes or reopens", () => {
    const tickets = [
      ticket("a", status("doing")),
      ticket("b", status("dropped"), { completed: true }),
    ];
    const plan = (to: string, by = completion) =>
      planChanges(tickets, column, option(to), by);
    expect(plan("done")).toMatchObject({ completes: 1, reopens: 0 });
    expect(plan("ready")).toMatchObject({ completes: 0, reopens: 1 });
    // Another column than the one that completes them
    const other = { ...completion, statusColumn: { id: "x", name: "X" } };
    expect(plan("done", other)).toMatchObject({ completes: 0, reopens: 0 });
  });
});

it("tells the ID and the other people of a ticket", () => {
  const shared = ticket("a", undefined, { assignees: ["Mona", "Zoe"] });
  expect(uniqueIdOf(shared)).toBe("TOD-a");
  expect(describePeople(shared, "Mona")).toBe("You, Zoe");
  expect(describePeople(shared, undefined)).toBe("Mona, Zoe");
  expect(
    describePeople(ticket("a", undefined, { assignees: ["Mona"] }), "Mona"),
  ).toBeNull();
});

it("shows a few short options next to each other, if there's room", () => {
  const few = ["Doing", "Ready", "Done"];
  expect(fitInBar(few, "Status", 800)).toBe(true);
  expect(fitInBar(few, "Status", 480)).toBe(false);
  expect(fitInBar([...few, ...few, ...few], "Status", 800)).toBe(false);
});
