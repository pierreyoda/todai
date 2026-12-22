import { expect, it } from "vitest";
import { bySprint, offeredFor, withoutEnd } from "./sprintOffers";
import type { SprintOffer, Ticket } from "./types";

type Id = SprintOffer["sprintId"];

const id = (name: string) => name as Id;
const ticket = (name: string, sprint: string | null) =>
  ({ id: id(name), sprintId: sprint && id(sprint) }) as Ticket;

const left = ticket("left", "s42");
const other = ticket("other", null);
const later = ticket("later", "s42");
const offers: SprintOffer[] = [
  { sprintId: id("s43"), tickets: [left, other] },
  { sprintId: id("s44"), tickets: [later] },
];

it("finds the tickets offered for a sprint", () => {
  expect(offeredFor(offers, id("s43"))).toEqual([left, other]);
  expect(offeredFor(offers, id("s45"))).toEqual([]);
});

it("doesn't count again what's left of a sprint that ended", () => {
  const end = { from: id("s42"), to: id("s43") };
  expect(withoutEnd(offers, end)).toEqual([
    { sprintId: "s43", tickets: [other] },
    offers[1],
  ]);
  expect(withoutEnd([{ ...offers[0], tickets: [left] }], end)).toEqual([]);
  expect(withoutEnd(offers, undefined)).toEqual(offers);
});

it("groups the tickets by the sprint they go back to", () => {
  const deleted = ticket("deleted", "gone");
  expect(bySprint([left, other, later, deleted], [{ id: id("s42") }])).toEqual([
    { sprintId: "s42", tickets: [left, later] },
    { sprintId: null, tickets: [other, deleted] },
  ]);
});
