import type { UUID } from "node:crypto";
import { QueryClient, type QueryKey } from "@tanstack/svelte-query";
import { describe, expect, it } from "vitest";

import type { Day } from "#core/time";
import { tagKeys } from "#domains/tags";
import type { Ticket, TicketMonth } from "../model/types";
import {
  invalidateTicketsOf,
  setCachedTicketDescription,
  ticketKeys,
} from "./queries";

describe("invalidateTicketsOf", () => {
  const keys = {
    sameDay: ticketKeys.day("2026-10-03"),
    sameMonthDay: ticketKeys.day("2026-10-31"),
    sameMonth: ticketKeys.month("2026-10"),
    months: ticketKeys.months(),
    otherMonth: ticketKeys.month("2026-09"),
    otherMonthDay: ticketKeys.day("2026-09-30"),
    unfinished: ticketKeys.unfinishedBefore("2026-11-02"),
    tags: tagKeys.all,
  };

  it("refreshes the day's month, its days, the months statistics and the unfinished tickets only", async () => {
    const queryClient = new QueryClient();
    for (const key of Object.values(keys)) {
      queryClient.setQueryData(key, []);
    }

    await invalidateTicketsOf(queryClient, "2026-10-03");

    const invalidated = Object.fromEntries(
      Object.entries(keys).map(([name, key]) => [
        name,
        queryClient.getQueryState(key)?.isInvalidated,
      ]),
    );
    expect(invalidated).toEqual({
      sameDay: true,
      sameMonthDay: true,
      sameMonth: true,
      months: true,
      otherMonth: false,
      otherMonthDay: false,
      // Possibly from another month than the day's
      unfinished: true,
      tags: false,
    });
  });
});

describe("setCachedTicketDescription", () => {
  const DATE = new Date("2026-10-01T00:00:00Z");

  const ticket = (id: string, day: Day, description?: string): Ticket => ({
    id: id as UUID,
    day,
    title: id,
    description,
    completed: false,
    position: id,
    createdAt: DATE,
    updatedAt: DATE,
    urgent: false,
    tagIds: [],
    links: [],
  });

  const edited = ticket("edited", "2026-10-03", "Before");
  const sameDay = ticket("same-day", "2026-10-03");
  const otherDay = ticket("other-day", "2026-10-04");
  const otherMonth = ticket("other-month", "2026-09-30");
  const months: TicketMonth[] = [
    {
      month: "2026-10",
      count: 3,
      completedCount: 0,
      estimatedMinutes: 0,
      estimatedPoints: 0,
    },
  ];

  /** The cached lists, by name: the edited ticket's, then others. */
  const withLists = () => {
    const lists: Record<string, [QueryKey, unknown]> = {
      day: [ticketKeys.day("2026-10-03"), [edited, sameDay]],
      month: [ticketKeys.month("2026-10"), [edited, sameDay, otherDay]],
      unfinished: [
        ticketKeys.unfinishedBefore("2026-10-05"),
        [edited, otherDay],
      ],
      otherDay: [ticketKeys.day("2026-10-04"), [otherDay]],
      otherMonth: [ticketKeys.month("2026-09"), [otherMonth]],
      otherUnfinished: [
        ticketKeys.unfinishedBefore("2026-10-01"),
        [otherMonth],
      ],
      months: [ticketKeys.months(), months],
    };
    const queryClient = new QueryClient();
    for (const [key, data] of Object.values(lists)) {
      queryClient.setQueryData(key, data);
    }
    const data = (name: string) => queryClient.getQueryData(lists[name][0]);
    return { queryClient, lists, data };
  };

  it("sets it in the lists holding the ticket", () => {
    const { queryClient, data } = withLists();

    setCachedTicketDescription(queryClient, edited, "After");

    const after = { ...edited, description: "After" };
    expect(data("day")).toEqual([after, sameDay]);
    expect(data("month")).toEqual([after, sameDay, otherDay]);
    expect(data("unfinished")).toEqual([after, otherDay]);
  });

  it("removes it with `undefined`", () => {
    const { queryClient, data } = withLists();

    setCachedTicketDescription(queryClient, edited, undefined);

    expect((data("day") as Ticket[])[0].description).toBeUndefined();
  });

  it("leaves the other tickets and the lists without the ticket as they are", () => {
    const { queryClient, lists, data } = withLists();

    setCachedTicketDescription(queryClient, edited, "After");

    expect((data("day") as Ticket[])[1]).toBe(sameDay);
    for (const name of [
      "otherDay",
      "otherMonth",
      "otherUnfinished",
      "months",
    ]) {
      expect(data(name), name).toBe(lists[name][1]);
    }
  });
});
