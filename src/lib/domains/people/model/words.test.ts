import { expect, it } from "vitest";
import {
  describeAbsence,
  describeChantier,
  describeLinks,
  describePerson,
  describeTeam,
  describeTotal,
  nameList,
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
    cancelled: 0,
    chantierNames: ["A", "B", "C", "D", "E"],
  };
  expect(describePerson(zoe, " in Sprint 24")).toBe(
    "6 tickets in Sprint 24 · 1 completed · A, B, C +2",
  );
  expect(describePerson({ ...zoe, cancelled: 2 }, "")).toBe(
    "6 tickets · 1 completed · 2 cancelled · A, B, C +2",
  );
  const idle = { ...zoe, tickets: 0, completed: 0, chantierNames: [] };
  expect(describePerson(idle, "")).toBe("0 tickets");

  const others = {
    key: "others",
    name: "Other chantiers",
    progress: undefined,
    tickets: 12,
    completed: 0,
    cancelled: 0,
    chantiers: 63,
    people: [zoe],
  } as const;
  // Told apart, with its ring
  const progress = { percent: 40, parts: [], ghost: 0, facts: [] };
  const chantier = { ...others, people: [zoe], cancelled: 2, progress };
  expect(describeChantier({ ...others, people: [zoe] }, "")).toBe(
    "63 chantiers · 1 person · 12 tickets",
  );
  expect(describeChantier(chantier, "")).toBe("1 person · 12 tickets");

  const team = { people: [zoe], chantiers: [], lines: [] };
  const total = {
    people: 1,
    tickets: 14,
    cancelled: 0,
    chantiers: 5,
    withoutChantier: 0,
  };
  expect(describeTeam({ ...team, total }, " in Sprint 24")).toBe(
    "1 person on 5 chantiers · 14 tickets in Sprint 24",
  );
  const more = { ...total, people: 4, withoutChantier: 2 };
  expect(describeTeam({ ...team, total: more }, "")).toBe(
    "4 people on 5 chantiers · 14 tickets · 2 without a chantier · 3 more people aren't shown",
  );
});

it("tells how far the tickets of those who are pressed are", () => {
  expect(nameList(["Zoe"])).toBe("Zoe");
  expect(nameList(["Zoe", "Tom"])).toBe("Zoe and Tom");
  expect(nameList(["Zoe", "Tom", "Others"])).toBe("Zoe, Tom and Others");
  const total = {
    names: "Zoe",
    percent: 33,
    completedCount: 1,
    cancelledCount: 0,
    count: 3,
  };
  expect(describeTotal(total)).toBe("Zoe: 33% completed, 1 of 3 tickets");
  expect(describeTotal({ ...total, count: 0 })).toBe("Zoe: no ticket here");
  const some = { ...total, cancelledCount: 2 };
  expect(describeTotal(some)).toBe(
    "Zoe: 33% completed, 1 of 3 tickets, 2 cancelled",
  );
  expect(describeTotal({ ...some, count: 0 })).toBe("Zoe: 2 cancelled tickets");
});

it("tells that nobody of those who are pressed has a ticket", () => {
  const person = { id: "z", name: "Zoe", isMe: false, githubLogin: null };
  const zoe = { name: "Zoe", person };
  const you = { name: "You", person: { ...person, isMe: true } };
  expect(describeAbsence([zoe])).toBe("Zoe has no ticket here");
  expect(describeAbsence([you])).toBe("You have no ticket here");
  expect(describeAbsence([you, zoe])).toBe("You and Zoe have no ticket here");
  expect(describeAbsence([{ name: "Others", person: null }])).toBe(
    "No ticket here for “Others”",
  );
});
