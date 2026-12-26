import type { UUID } from "node:crypto";
import type { TicketStatus } from "#domains/tickets";
import type { ChartTicket, PlanningChart } from "./types";

/** At `hour` of a local day, e.g. `at("2026-12-14", 12)`. */
export const at = (day: string, hour = 0): Date => {
  const date = new Date(`${day}T00:00:00`);
  date.setHours(hour);
  return date;
};

export const status = (
  id: string,
  values: Partial<TicketStatus> = {},
): TicketStatus => ({
  id,
  name: id,
  color: "blue",
  isHidden: false,
  isFinished: false,
  isAlmostDone: false,
  isCancelled: false,
  dateColumnId: `date of ${id}`,
  isDateColumnMissing: false,
  ...values,
});

let count = 0;

/** A ticket to do of 5 points, there since before the record. */
export const ticket = (values: Partial<ChartTicket> = {}): ChartTicket => {
  count += 1;
  return {
    id: `t${count}` as UUID,
    title: `Ticket ${count}`,
    notionId: null,
    people: [],
    chantierId: null,
    isHere: true,
    state: "left",
    weight: 5,
    isSynced: true,
    statusId: null,
    dates: [],
    createdAt: at("2026-11-01"),
    startedAt: null,
    completedAt: null,
    almostDoneAt: null,
    stays: [{ joinedAt: null, leftAt: null }],
    ...values,
  };
};

export const completed = (
  day: Date,
  values: Partial<ChartTicket> = {},
): ChartTicket =>
  ticket({
    state: "completed",
    completedAt: day,
    almostDoneAt: day,
    ...values,
  });

export const chart = (
  tickets: ChartTicket[],
  values: Partial<PlanningChart> = {},
): PlanningChart => ({
  recordedAt: at("2026-11-01"),
  statuses: [],
  tickets,
  ...values,
});
