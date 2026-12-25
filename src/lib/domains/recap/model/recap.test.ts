import { describe, expect, it } from "vitest";
import type { TeamPerson } from "#domains/people";
import { pageOf, person, ticket } from "./fixtures";
import { createRecap, spotOf } from "./recap";
import type { RecapTicket } from "./types";

const mona = person("Mona", "mona", true);
const zoe = person("Zoe", "zoe-m");
const ines = person("Ines");
const people = [mona, zoe, ines];

/** The IDs of the tickets by column, and the numbers of the others. */
const show = (
  tickets: RecapTicket[],
  { hasTeam = true, among = people as TeamPerson[] } = {},
) => {
  const { columns, outside, unknown } = createRecap(tickets, among, hasTeam);
  const held = columns.map((column) => [
    column.person?.name ?? "Nobody",
    column.tickets.map(({ id }) => id).join(" "),
  ]);
  return { ...Object.fromEntries(held), outside, unknown };
};
const empty = { Mona: "", Zoe: "", Ines: "", outside: 0, unknown: 0 };

describe("createRecap", () => {
  it("gives a synced ticket to each of its people in the recap", () => {
    const tickets = [
      ticket("a", { page: pageOf("Zoe", "Someone") }),
      ticket("b", { page: pageOf("Ines", "Zoe") }),
    ];
    expect(show(tickets)).toEqual({ ...empty, Zoe: "a b", Ines: "b" });
  });

  it("gives a ticket to who has it in todai, once", () => {
    const tickets = [
      ticket("a", { assignee: "zoe-m" }),
      ticket("b", { assignee: "zoe-m", page: pageOf("Zoe") }),
      ticket("c", { assignee: "zoe-m", page: pageOf("Ines") }),
      ticket("d", { assignee: "zoe-m", page: { url: null, people: null } }),
    ];
    expect(show(tickets)).toEqual({ ...empty, Zoe: "a b c d", Ines: "c" });
  });

  it("puts the tickets that nobody has last, if there are some", () => {
    const tickets = [ticket("a", { page: pageOf() }), ticket("b")];
    expect(show(tickets)).toEqual({ ...empty, Nobody: "a b" });
    expect(
      createRecap(tickets, people, true).columns.at(-1)?.person,
    ).toBeNull();
    expect(show([])).toEqual(empty);
  });

  it("gives the regular tickets to the user without a team", () => {
    const tickets = [ticket("a"), ticket("b", { page: pageOf() })];
    expect(show(tickets, { hasTeam: false })).toEqual({
      ...empty,
      Mona: "a",
      Nobody: "b",
    });
    expect(show(tickets, { hasTeam: false, among: [zoe] })).toEqual({
      Zoe: "",
      Nobody: "a b",
      outside: 0,
      unknown: 0,
    });
  });

  it("counts the tickets of the people who aren't there", () => {
    const tickets = [
      ticket("a", { page: pageOf("Someone") }),
      ticket("b", { assignee: "tom" }),
      ticket("c", { assignee: "tom", page: pageOf() }),
    ];
    expect(show(tickets)).toEqual({ ...empty, outside: 3 });
  });

  it("counts the tickets whose people aren't known", () => {
    const page = { url: null, people: null };
    const tickets = [
      ticket("a", { page }),
      ticket("b", { page, assignee: "tom" }),
    ];
    expect(show(tickets)).toEqual({ ...empty, unknown: 2 });
  });

  it("counts the almost done tickets among those in progress, but apart in the bars", () => {
    const { total } = createRecap(
      [
        ticket("a", { status: "inProgress", page: pageOf("Mona") }),
        ticket("b", {
          status: "inProgress",
          isAlmostDone: true,
          page: pageOf("Mona"),
        }),
      ],
      people,
      true,
    );
    expect(total.counts).toEqual({
      toDo: 0,
      inProgress: 2,
      almostDone: 1,
      done: 0,
      cancelled: 0,
    });
    expect(total.progress).toMatchObject({
      count: 2,
      completedCount: 0,
      almostDoneCount: 1,
      startedCount: 1,
      cancelledCount: 0,
    });
  });

  it("counts each ticket once in the total", () => {
    const { total, columns } = createRecap(
      [
        ticket("a", { status: "inProgress", page: pageOf("Mona", "Zoe") }),
        ticket("b", { status: "done", page: pageOf("Zoe") }),
        ticket("c", { page: pageOf() }),
        ticket("d", { status: "done", page: pageOf("Someone") }),
      ],
      people,
      true,
    );
    expect(total.counts).toEqual({
      toDo: 1,
      inProgress: 1,
      almostDone: 0,
      done: 1,
      cancelled: 0,
    });
    expect(columns[1]?.counts).toEqual({
      toDo: 0,
      inProgress: 1,
      almostDone: 0,
      done: 1,
      cancelled: 0,
    });
    expect(total.progress).toMatchObject({
      count: 3,
      completedCount: 1,
      almostDoneCount: 0,
      startedCount: 1,
      cancelledCount: 0,
    });
  });

  it("gives the tickets without a weight the median of the whole sprint, in each column", () => {
    const { total, columns } = createRecap(
      [
        ticket("a", { status: "done", page: pageOf("Mona") }),
        ticket("b", { weight: 2, page: pageOf("Mona") }),
        ticket("c", { page: pageOf("Zoe") }),
        ticket("d", { weight: 8, page: pageOf("Zoe") }),
        // Not in the recap, but in the sprint
        ticket("e", { weight: 13, page: pageOf("Someone") }),
      ],
      people,
      true,
    );
    const weights = (tickets: RecapTicket[] = []) =>
      tickets.map(({ weight }) => weight);
    expect(weights(columns[0]?.tickets)).toEqual([8, 2]);
    expect(weights(columns[1]?.tickets)).toEqual([8, 8]);
    expect(columns[0]?.progress.weights).toEqual([
      { state: "completed", weight: 8, count: 1 },
      { state: "left", weight: 2, count: 1 },
    ]);
    expect(total.progress.count).toBe(4);
  });
});

describe("spotOf", () => {
  const tickets = [
    ticket("a", { status: "inProgress", weight: 5 }),
    ticket("b", { status: "inProgress", isAlmostDone: true }),
    ticket("c", { status: "inProgress", weight: 3 }),
    ticket("d"),
    ticket("e", { status: "done" }),
  ];
  const spot = (id: string) => spotOf(tickets, ticket(id).id);

  it("tells where a ticket is among those as far as it", () => {
    const only = { start: 0, size: 4, total: 4 };
    expect(spot("a")).toEqual({
      state: "started",
      start: 0,
      size: 5,
      total: 8,
    });
    expect(spot("c")).toEqual({
      state: "started",
      start: 5,
      size: 3,
      total: 8,
    });
    expect(spot("b")).toEqual({ state: "almostDone", ...only });
    expect(spot("d")).toEqual({ state: "left", ...only });
    expect(spot("e")).toEqual({ state: "completed", ...only });
  });

  it("is nowhere without a ticket, or once it's gone", () => {
    expect(spotOf(tickets, null)).toBeUndefined();
    expect(spot("gone")).toBeUndefined();
  });
});
