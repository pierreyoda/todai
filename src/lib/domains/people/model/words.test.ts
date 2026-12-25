import { expect, it } from "vitest";
import {
  describeChantier,
  describeLinks,
  describePerson,
  describeTeam,
  plural,
} from "./words";

it("counts in words", () => {
  expect(plural(1, "ticket")).toBe("1 ticket");
  expect(plural(0, "ticket")).toBe("0 tickets");
  expect(plural(2, "more person", "more people")).toBe("2 more people");
});

it("tells who is linked to GitHub, and who's to confirm", () => {
  const people = [{ githubLogin: "tom" }, { githubLogin: null }];
  expect(describeLinks(people, 1)).toBe(
    "1 of 2 linked to GitHub · 1 to confirm",
  );
  expect(describeLinks(people, 0)).toBe("1 of 2 linked to GitHub");
});

it("tells who does what under the drawing", () => {
  const zoe = {
    id: "zoe",
    name: "Zoe Martin",
    isMe: false,
    githubLogin: null,
    tickets: 6,
    completed: 1,
    chantierNames: ["A", "B", "C", "D", "E"],
  };
  expect(describePerson(zoe, " in Sprint 24")).toBe(
    "6 tickets in Sprint 24 · 1 completed · A, B, C +2",
  );
  const idle = { ...zoe, tickets: 0, completed: 0, chantierNames: [] };
  expect(describePerson(idle, "")).toBe("0 tickets");

  const others = {
    key: "others",
    name: "Other chantiers",
    percent: undefined,
    tickets: 12,
    completed: 0,
    chantiers: 63,
    people: [zoe],
  } as const;
  const chantier = { ...others, people: [zoe], percent: 40 };
  expect(describeChantier({ ...others, people: [zoe] }, "")).toBe(
    "63 chantiers · 1 person · 12 tickets",
  );
  expect(describeChantier(chantier, "")).toBe(
    "1 person · 12 tickets · 40% completed",
  );

  const team = { people: [zoe], chantiers: [], lines: [] };
  const total = { people: 1, tickets: 14, chantiers: 5, withoutChantier: 0 };
  expect(describeTeam({ ...team, total }, " in Sprint 24")).toBe(
    "1 person on 5 chantiers · 14 tickets in Sprint 24",
  );
  const more = { ...total, people: 4, withoutChantier: 2 };
  expect(describeTeam({ ...team, total: more }, "")).toBe(
    "4 people on 5 chantiers · 14 tickets · 2 without a chantier · 3 more people aren't shown",
  );
});
