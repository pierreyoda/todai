import { describe, expect, it } from "vitest";
import type { Ticket } from "../model/types";
import { GROUP_SIZE, TicketGroups } from "./ticketGroups.svelte";

const tickets = (count: number) =>
  Array.from({ length: count }, (_, n) => ({ title: `${n}` }) as Ticket);

describe("TicketGroups", () => {
  it("shows all of a few tickets", () => {
    const groups = new TicketGroups(() => tickets(GROUP_SIZE));
    expect(groups.shown).toHaveLength(GROUP_SIZE);
    expect(groups.hiddenCount).toBe(0);
  });

  it("shows the first ones of many tickets, then more each time", () => {
    const groups = new TicketGroups(() => tickets(GROUP_SIZE * 2 + 1));
    expect(groups.shown.at(-1)?.title).toBe(`${GROUP_SIZE - 1}`);
    expect(groups.hiddenCount).toBe(GROUP_SIZE + 1);
    groups.showMore();
    expect(groups.hiddenCount).toBe(1);
    groups.showMore();
    expect(groups.shown).toHaveLength(GROUP_SIZE * 2 + 1);
    expect(groups.hiddenCount).toBe(0);
  });
});
