import type { UUID } from "node:crypto";
import { expect, it } from "vitest";
import type { PeopleTickets, TeamPerson } from "./types";
import { workByPerson } from "./work";

const SHOWN = "11111111-1111-4111-8111-111111111111" as UUID;
const DISMISSED = "22222222-2222-4222-8222-222222222222" as UUID;

const person = (id: string): TeamPerson => ({
  id,
  name: id,
  isMe: false,
  githubLogin: null,
});
const tickets = (changes: Partial<PeopleTickets>): PeopleTickets => ({
  people: ["zoe"],
  assignee: null,
  isSynced: true,
  chantierId: null,
  isInSprint: false,
  state: "left",
  weight: null,
  count: 1,
  ...changes,
});

it("counts the tickets of the sprint, and the chantiers that are shown", () => {
  const works = workByPerson(
    [
      tickets({ isInSprint: true, count: 2, chantierId: SHOWN }),
      tickets({ people: ["zoe", "tom", "ada"], isInSprint: true }),
      tickets({ chantierId: SHOWN }),
      tickets({ chantierId: DISMISSED }),
    ],
    [person("zoe"), person("tom"), person("ines")],
    false,
    new Set([SHOWN]),
  );
  expect(works.get("zoe")).toEqual({ tickets: 3, chantiers: new Set([SHOWN]) });
  expect(works.get("tom")).toEqual({ tickets: 1, chantiers: new Set() });
  expect(works.get("ines")?.tickets).toBe(0);
});
