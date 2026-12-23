import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import {
  chantierCards,
  chantiersById,
  groupByChantier,
  peopleByChantier,
} from "./chantiers";
import { chantier, pageOf, person, ticket, ticketsIn } from "./fixtures";
import { createRecap } from "./recap";
import type { ChantierGroup } from "./types";

const known = chantiersById([
  chantier("Added", { fromSprint: true }),
  chantier("Billing"),
  chantier("Client"),
  chantier("Dismissed", { fromSprint: true, isDismissed: true }),
  chantier("Export"),
]);
const names = (groups: readonly ChantierGroup[]) =>
  groups.map((group) => group.chantier?.name ?? "None");

describe("groupByChantier", () => {
  it("ignores the deleted chantiers", () => {
    const groups = groupByChantier(
      [
        ticket("a", { chantier: "Gone" }),
        ticket("b"),
        ...ticketsIn("Client", "done"),
      ],
      known,
    );
    expect(names(groups)).toEqual(["Client", "None"]);
    expect(groups[1]?.tickets.map(({ id }) => id)).toEqual(["a", "b"]);
    expect(groups[0]?.counts).toEqual({ toDo: 0, inProgress: 0, done: 1 });
  });
});

describe("chantierCards", () => {
  it("puts the chantiers of the user first, and those most in progress", () => {
    const { cards, dismissed, finished } = chantierCards(
      [
        ...ticketsIn(undefined, "inProgress", "inProgress", "inProgress"),
        ...ticketsIn("Added", "inProgress", "inProgress"),
        ...ticketsIn("Billing", "toDo"),
        ...ticketsIn("Client", "toDo", "done"),
        ...ticketsIn("Export", "inProgress"),
        ...ticketsIn("Dismissed", "toDo"),
      ],
      known,
    );
    expect(names(cards)).toEqual([
      "Export",
      "Billing",
      "Client",
      "Added",
      "None",
    ]);
    expect(names(dismissed)).toEqual(["Dismissed"]);
    expect(finished).toEqual([]);
  });

  it("sets the finished ones apart, but for the tickets without any", () => {
    const { cards, dismissed, finished } = chantierCards(
      [
        ...ticketsIn("Billing", "done", "done"),
        ...ticketsIn("Dismissed", "done"),
        ...ticketsIn(undefined, "done"),
      ],
      known,
    );
    expect(names(cards)).toEqual(["None"]);
    expect(dismissed).toEqual([]);
    expect(names(finished)).toEqual(["Billing", "Dismissed"]);
  });
});

describe("peopleByChantier", () => {
  it("tells who has tickets of each one, in the order of the columns", () => {
    const { columns } = createRecap(
      [
        ticket("a", { chantier: "Client", page: pageOf("Zoe") }),
        ticket("b", { chantier: "Client", page: pageOf("Mona", "Zoe") }),
        ticket("c", { chantier: "Export", page: pageOf("Zoe") }),
        ticket("d", { chantier: "Billing", page: pageOf() }),
      ],
      [person("Mona"), person("Zoe")],
      true,
    );
    const people = peopleByChantier(columns);
    const of = (id: string) => people.get(id as UUID)?.map(({ name }) => name);
    expect(of("Client")).toEqual(["Mona", "Zoe"]);
    expect(of("Export")).toEqual(["Zoe"]);
    expect(of("Billing")).toBeUndefined();
  });
});
