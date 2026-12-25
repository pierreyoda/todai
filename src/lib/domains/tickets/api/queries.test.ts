import type { UUID } from "node:crypto";
import { QueryClient, type QueryKey } from "@tanstack/svelte-query";
import { describe, expect, it } from "vitest";

import type { Day } from "#core/time";
import { planningKeys } from "#domains/planning";
import { tagKeys } from "#domains/tags";
import type { Ticket, TicketMonth } from "../model/types";
import {
  invalidateTickets,
  setCachedTicketDescription,
  ticketKeys,
} from "./queries";

const dayKey = (day: Day) => ticketKeys.scope({ kind: "day", day });

describe("invalidateTickets", () => {
  const keys = {
    day: dayKey("2026-10-03"),
    backlog: ticketKeys.scope({ kind: "backlog" }),
    month: ticketKeys.month("2026-10"),
    months: ticketKeys.months(),
    unfinished: ticketKeys.unfinishedBefore("2026-11-02"),
    byIds: ticketKeys.byIds(["a"]),
    sprints: planningKeys.sprints(),
    chantiers: planningKeys.chantiers(),
    tags: tagKeys.all,
  };

  it("refreshes every list, the months statistics and the progress of the plannings only", async () => {
    const queryClient = new QueryClient();
    for (const key of Object.values(keys)) {
      queryClient.setQueryData(key, []);
    }

    await invalidateTickets(queryClient);

    for (const [name, key] of Object.entries(keys)) {
      expect(queryClient.getQueryState(key)?.isInvalidated, name).toBe(
        name !== "tags",
      );
    }
  });
});

describe("setCachedTicketDescription", () => {
  const DATE = new Date("2026-10-01T00:00:00Z");

  const ticket = (
    id: string,
    day: Day | null,
    description: string | null = null,
  ): Ticket => ({
    id: id as UUID,
    day,
    sprintId: null,
    chantierId: null,
    assignee: null,
    title: id,
    description,
    estimate: null,
    completedAt: null,
    deletedAt: null,
    startedAt: null,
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
  const unplanned = ticket("unplanned", null);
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
      day: [dayKey("2026-10-03"), [edited, sameDay]],
      month: [ticketKeys.month("2026-10"), [edited, sameDay, otherDay]],
      unfinished: [
        ticketKeys.unfinishedBefore("2026-10-05"),
        [edited, otherDay],
      ],
      backlog: [ticketKeys.scope({ kind: "backlog" }), [unplanned]],
      byIds: [ticketKeys.byIds(["edited"]), [edited]],
      otherDay: [dayKey("2026-10-04"), [otherDay]],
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
    expect(data("byIds")).toEqual([after]);
  });

  it("removes it with `null`", () => {
    const { queryClient, data } = withLists();

    setCachedTicketDescription(queryClient, edited, null);

    expect((data("day") as Ticket[])[0].description).toBeNull();
  });

  it("leaves the other tickets and the lists without the ticket as they are", () => {
    const { queryClient, lists, data } = withLists();

    setCachedTicketDescription(queryClient, edited, "After");

    expect((data("day") as Ticket[])[1]).toBe(sameDay);
    for (const name of [
      "backlog",
      "otherDay",
      "otherMonth",
      "otherUnfinished",
      "months",
    ]) {
      expect(data(name), name).toBe(lists[name][1]);
    }
  });
});
