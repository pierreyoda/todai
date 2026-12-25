import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import {
  ghostsOf,
  lightsOf,
  type TeamChantier,
  teamAtWork,
} from "./constellation";
import type { PeopleTickets, TeamPerson } from "./types";

const idOf = (i: number) =>
  `${String(i).padStart(8, "0")}-1111-4111-8111-111111111111` as UUID;
const PROGRESS = { percent: 50, parts: [], ghost: 0, facts: [] };
const chantier = (
  i: number,
  changes: Partial<TeamChantier> = {},
): TeamChantier => ({
  id: idOf(i),
  name: `Chantier ${i}`,
  isDismissed: false,
  progress: PROGRESS,
  ...changes,
});
const person = (id: string): TeamPerson => ({
  id,
  name: id,
  isMe: false,
  githubLogin: null,
});
const tickets = (
  people: string[],
  chantierId: UUID | null,
  changes: Partial<PeopleTickets> = {},
): PeopleTickets => ({
  people,
  assignee: null,
  isSynced: true,
  chantierId,
  isInSprint: true,
  state: "left",
  weight: null,
  count: 1,
  ...changes,
});
const SPRINT = { scope: "sprint", hasTeam: true } as const;
const CHANTIERS = { scope: "chantiers", hasTeam: true } as const;

describe("teamAtWork", () => {
  const people = [person("zoe"), person("tom"), person("ada")];
  const all = [
    tickets(["zoe"], idOf(1), { count: 2 }),
    tickets(["zoe", "tom"], idOf(1), { state: "completed" }),
    tickets(["zoe"], idOf(2), { isInSprint: false, count: 4 }),
    tickets(["tom"], null),
    tickets(["someone"], idOf(2)),
  ];

  it("draws the tickets of the sprint", () => {
    const team = teamAtWork(all, people, [chantier(1), chantier(2)], SPRINT);
    expect(team.lines).toEqual([
      {
        personId: "zoe",
        chantierKey: idOf(1),
        tickets: 3,
        completed: 1,
        cancelled: 0,
      },
      {
        personId: "tom",
        chantierKey: idOf(1),
        tickets: 1,
        completed: 1,
        cancelled: 0,
      },
    ]);
    expect(team.chantiers).toMatchObject([
      {
        key: idOf(1),
        tickets: 3,
        completed: 1,
        progress: PROGRESS,
        chantiers: 1,
      },
    ]);
    expect(team.people).toMatchObject([
      { id: "zoe", tickets: 3, chantierNames: ["Chantier 1"] },
      { id: "tom", tickets: 2, completed: 1 },
      { id: "ada", tickets: 0, chantierNames: [] },
    ]);
    expect(team.total).toEqual({
      people: 3,
      tickets: 4,
      cancelled: 0,
      chantiers: 1,
      withoutChantier: 1,
    });
  });

  it("draws the tickets of the chantiers, whatever their sprint", () => {
    // A deleted chantier has nothing to show
    const deleted = tickets(["ada"], idOf(9));
    const chantiers = [chantier(1), chantier(2)];
    const team = teamAtWork([...all, deleted], people, chantiers, CHANTIERS);
    expect(team.people.map((it) => it.tickets)).toEqual([7, 1, 0]);
    expect(team.total).toMatchObject({ tickets: 7, withoutChantier: 0 });
  });

  it("counts the cancelled tickets apart", () => {
    const some = [
      tickets(["zoe"], idOf(1), { state: "cancelled", count: 2 }),
      tickets(["zoe", "tom"], idOf(1)),
      tickets(["tom"], idOf(2), { state: "cancelled" }),
      tickets(["ada"], null, { state: "cancelled" }),
    ];
    const team = teamAtWork(some, people, [chantier(1), chantier(2)], SPRINT);
    expect(team.lines).toMatchObject([
      { personId: "zoe", tickets: 1, cancelled: 2 },
      { personId: "tom", tickets: 1, cancelled: 0 },
      { personId: "tom", tickets: 0, cancelled: 1 },
    ]);
    expect(team.total).toMatchObject({
      tickets: 1,
      cancelled: 4,
      withoutChantier: 0,
    });
  });

  it("gathers the smallest chantiers and the dismissed ones", () => {
    const chantiers = [
      chantier(0, { isDismissed: true }),
      ...Array.from({ length: 10 }, (_, i) => chantier(i + 1)),
    ];
    const team = teamAtWork(
      chantiers.map(({ id }, i) =>
        tickets(["zoe"], id, { count: i === 0 ? 50 : i }),
      ),
      people,
      chantiers,
      SPRINT,
    );
    expect(team.chantiers).toHaveLength(9);
    // In their own order
    expect(team.chantiers[0]?.name).toBe("Chantier 3");
    expect(team.chantiers.at(-1)).toMatchObject({
      key: "others",
      name: "Other chantiers",
      progress: undefined,
      chantiers: 3,
      tickets: 53,
    });
    expect(team.total.chantiers).toBe(11);
  });

  it("draws the first 12 people, and counts everyone", () => {
    const many = Array.from({ length: 15 }, (_, i) => person(`p${i}`));
    const team = teamAtWork(
      [tickets(["p14"], idOf(1)), tickets(["p1", "p13"], idOf(2))],
      many,
      [chantier(1), chantier(2)],
      SPRINT,
    );
    expect(team.people).toHaveLength(12);
    expect(team.chantiers.map(({ key }) => key)).toEqual([idOf(2)]);
    expect(team.total).toMatchObject({ people: 15, tickets: 2, chantiers: 2 });
  });
});

it("shows 5 lights at most", () => {
  expect([0, 3, 12].map((completed) => lightsOf({ completed }))).toEqual([
    0, 3, 5,
  ]);
});

it("shows 3 hollow lights at most", () => {
  expect([0, 2, 9].map((cancelled) => ghostsOf({ cancelled }))).toEqual([
    0, 2, 3,
  ]);
});
