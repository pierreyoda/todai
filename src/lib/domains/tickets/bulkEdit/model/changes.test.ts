import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import type { Sprint } from "#domains/planning";
import type { NotionColumn, NotionOption } from "../../links/model/types";
import type { Ticket } from "../../model/types";
import {
  describePeople,
  fitInRow,
  nameSprints,
  optionOf,
  planChanges,
  sprintChoices,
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
const to = (id: string) => ({ option: { column, to: option(id) } });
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
    const plan = planChanges([a, b, c, d], to("ready"), completion);
    const edit = { columnId: "st", optionId: "ready" };
    expect(plan.changes).toEqual([
      {
        ticket: a,
        option: { from: option("doing") },
        sprints: null,
        edit: {
          ticketId: "a",
          option: { ...edit, expected: "doing" },
          sprint: null,
        },
      },
      {
        ticket: c,
        option: { from: null },
        sprints: null,
        edit: {
          ticketId: "c",
          option: { ...edit, expected: null },
          sprint: null,
        },
      },
    ]);
    expect([plan.same, plan.unknown]).toEqual([[b], [d]]);
    expect([plan.completes, plan.reopens]).toEqual([0, 0]);
  });

  it("counts the tickets that it completes or reopens", () => {
    const tickets = [
      ticket("a", status("doing")),
      ticket("b", status("dropped"), { completed: true }),
    ];
    const plan = (id: string, by = completion) =>
      planChanges(tickets, to(id), by);
    expect(plan("done")).toMatchObject({ completes: 1, reopens: 0 });
    expect(plan("ready")).toMatchObject({ completes: 0, reopens: 1 });
    // Another column than the one that completes them
    const other = { ...completion, statusColumn: { id: "x", name: "X" } };
    expect(plan("done", other)).toMatchObject({ completes: 0, reopens: 0 });
  });
});

const sprint = (
  number: number,
  startDay: string,
  endDay: string,
  { synced = true, inNotion = true } = {},
) =>
  ({
    id: `s${number}`,
    name: `Sprint ${number}`,
    startDay,
    endDay,
    syncTickets: synced,
    notion: inNotion ? { url: "", isAvailable: true } : null,
  }) as unknown as Sprint;

const [s41, s42, s43, s44] = [
  sprint(41, "2026-11-23", "2026-12-06"),
  sprint(42, "2026-12-07", "2026-12-20"),
  sprint(43, "2026-12-21", "2027-01-03"),
  sprint(44, "2027-01-04", "2027-01-17", { synced: false }),
];
const sprints = [s41, s42, s43, s44];

describe("planChanges, to a sprint", () => {
  const previews = [
    { ticketId: "a", ended: [s42.id], open: [s43.id], canLeave: true },
    { ticketId: "b", ended: [s42.id], open: [s44.id], canLeave: false },
    { ticketId: "c", ended: [], open: [], canLeave: false },
  ].map((it) => ({ ...it, ticketId: it.ticketId as UUID }));
  const [a, b, c, d] = ["a", "b", "c", "d"].map((id) =>
    ticket(id, status("doing")),
  );
  const plan = (to: Sprint | null, isSingle = false, option?: string) =>
    planChanges(
      [a, b, c, d],
      {
        ...(option && {
          option: { column, to: { ...a, id: option } as never },
        }),
        sprint: { to, isSingle },
      },
      completion,
      previews,
      sprints,
    );
  const shown = (it: ReturnType<typeof plan>) =>
    it.changes.map(({ ticket, sprints }) => [
      ticket.id,
      nameSprints(sprints?.from ?? [], [s41, s42]),
      nameSprints(sprints?.to ?? [], [s41, s42]),
    ]);

  it("replaces the sprints that didn't end", () => {
    const next = plan(s44);
    expect(shown(next)).toEqual([
      ["a", "42 + 43", "42 + 44"],
      ["c", null, "44"],
    ]);
    expect([next.same, next.unknown]).toEqual([[b], [d]]);
    expect(next).toMatchObject({ leaves: 1, keepsEnded: true });
    expect(next.changes[0].edit).toEqual({
      ticketId: "a",
      option: null,
      sprint: { expected: ["s43"], sprintId: "s44", isSingle: false },
    });

    const none = plan(null);
    expect(shown(none)).toEqual([
      ["a", "42 + 43", "42"],
      ["b", "42 + 44", "42"],
    ]);
    expect(none.same).toEqual([c]);
    expect(none.changes[0].edit.sprint?.sprintId).toBeNull();
  });

  it("puts them back in the previous one", () => {
    // Once it's the new one, it's no longer one of those that the tickets stay in
    const back = planChanges(
      [a, b, c],
      { sprint: { to: s42, isSingle: false } },
      completion,
      [
        { ...previews[0], ended: [], open: [s42.id, s43.id] },
        { ...previews[1], ended: [s41.id], open: [s42.id] },
        previews[2],
      ],
      sprints,
    );
    expect(shown(back)).toEqual([
      ["a", "42 + 43", "42"],
      ["c", null, "42"],
    ]);
    expect(back.same).toEqual([b]);
    expect(back.keepsEnded).toBe(false);
  });

  it("only leaves the new one where there can't be more", () => {
    const next = plan(s44, true);
    expect(shown(next)[0]).toEqual(["a", "42 + 43", "44"]);
    expect(next.keepsEnded).toBe(false);
  });

  it("changes what differs only, along with a status", () => {
    const done = plan(s44, false, "done");
    expect(
      done.changes.map(({ ticket, option, sprints }) => [
        ticket.id,
        !!option,
        !!sprints,
      ]),
    ).toEqual([
      ["a", true, true],
      ["b", true, false],
      ["c", true, true],
    ]);
    expect(done).toMatchObject({ completes: 3, leaves: 1, unknown: [d] });
    // Both are checked and written again, even the one that's the same
    expect(done.changes[1].edit.sprint?.expected).toEqual(["s44"]);
    expect(plan(s44, false, "doing").same).toEqual([b]);
  });
});

it("names sprints by what tells them apart", () => {
  expect(nameSprints([s42, s43], sprints)).toBe("42 + 43");
  const other = { id: s41.id, name: "Winter" };
  expect(nameSprints([s42, other], [...sprints, other])).toBe(
    "Sprint 42 + Winter",
  );
  expect(nameSprints([s41, s42, other], [...sprints, other])).toBe(
    "Sprint 41 + 42 + Winter",
  );
  expect(nameSprints([], sprints)).toBeNull();
});

it("offers the sprints of Notion, from the previous one", () => {
  const own = sprint(50, "2026-12-21", "2027-01-03", { inNotion: false });
  const later = sprint(45, "2027-01-18", "2027-01-31");
  const all = [s41, s42, s43, own, s44, later];
  expect(sprintChoices(all, "2026-12-24")).toEqual([
    { sprint: s42, mark: "previous" },
    { sprint: s43, mark: "current" },
    { sprint: s44, mark: "next" },
    { sprint: later },
  ]);
  expect(sprintChoices([s41], "2026-12-24")).toEqual([
    { sprint: s41, mark: "previous" },
  ]);
  expect(sprintChoices([own], "2026-12-24")).toEqual([]);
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
  expect(fitInRow(few, "Status", 460)).toBe(true);
  expect(fitInRow(few, "Status", 140)).toBe(false);
  expect(fitInRow([...few, ...few, ...few], "Status", 460)).toBe(false);
});
