import { type Day, dateToTodaiDate, daysBetween } from "#core/time";
import type { TicketStatus } from "#domains/tickets";
import type { ChartTicket, PlanningChart } from "./types";
import { countOf } from "./words";

/** In days: a ticket that is longer in its status is worth a look. */
export const LONG_STAY = 10;

/** The tickets that have been in the same status, for as many days. */
export type StatusRow = {
  key: string;
  label: string;
  /** Of Notion. `null` for those in progress in todai only. */
  status: TicketStatus | null;
  /** From the most recent one. */
  tickets: { ticket: ChartTicket; days: number; isLong: boolean }[];
};

export type StatusDays = {
  rows: StatusRow[];
  summary: string;
  /** How many have no date for their status, if there are some. */
  note: string | null;
};

const daysSince = (at: Date, today: Day): number =>
  Math.max(0, daysBetween(dateToTodaiDate(at), today));

/** For how many days each ticket in progress, or almost done, has been in its status. */
export const statusDays = (chart: PlanningChart, now: Date): StatusDays => {
  const today = dateToTodaiDate(now);
  const tickets = chart.tickets.filter(
    ({ isHere, state }) =>
      isHere && (state === "started" || state === "almostDone"),
  );
  const row = (
    key: string,
    label: string,
    status: TicketStatus | null,
    since: (ticket: ChartTicket) => Date | null | undefined,
  ): StatusRow => ({
    key,
    label,
    status,
    tickets: tickets
      .flatMap((ticket) => {
        const at = since(ticket);
        if (!at) return [];
        const days = daysSince(at, today);
        return [{ ticket, days, isLong: days > LONG_STAY }];
      })
      .sort((a, b) => a.days - b.days),
  });
  const rows = [
    ...chart.statuses.map((status) =>
      row(status.id, status.name, status, ({ statusId, dates }) =>
        statusId === status.id
          ? dates.find((date) => date.statusId === status.id)?.gotAt
          : null,
      ),
    ),
    row("todai", "In progress in todai", null, ({ isSynced, startedAt }) =>
      isSynced ? null : startedAt,
    ),
  ].filter((it) => it.tickets.length > 0);

  const shown = rows.flatMap((it) => it.tickets);
  const longCount = shown.filter((it) => it.isLong).length;
  const undated = tickets.length - shown.length;
  const inProgress = countOf(tickets.length, "ticket");
  const summary =
    tickets.length === 0
      ? "No ticket is in progress"
      : longCount === 0
        ? `${inProgress} in progress, none for more than ${LONG_STAY} days in the same status`
        : `${longCount} of ${inProgress} in progress ${longCount === 1 ? "has" : "have"} been in the same status for more than ${LONG_STAY} days`;
  return {
    rows,
    summary,
    note:
      undated === 0
        ? null
        : `${countOf(undated, "ticket")} in progress ${undated === 1 ? "has" : "have"} no date for ${undated === 1 ? "its" : "their"} status`,
  };
};

const DAY = 24 * 60 * 60 * 1000;
/** Fewer than that tell nothing usual. */
const MIN_TICKETS = 5;

export type StatusTime = {
  status: TicketStatus;
  /** In days. `null` if too few tickets tell it. */
  median: number | null;
  /** How many tickets tell it. */
  count: number;
};

export type StatusTimes = {
  rows: StatusTime[];
  /** How many tickets are completed. */
  completedCount: number;
  /** Whether enough of them have dates, for it to be worth a chart. */
  isKnown: boolean;
  summary: string;
};

const medianOf = (values: readonly number[]): number => {
  const sorted = [...values].sort((a, b) => a - b);
  const at = (index: number) => sorted[index] ?? 0;
  return (
    (at(Math.floor((sorted.length - 1) / 2)) +
      at(Math.floor(sorted.length / 2))) /
    2
  );
};

/** How long `ticket`, completed, was in each of its statuses, in days: until its next date. */
const timesOf = (
  { dates, completedAt }: ChartTicket,
  statuses: readonly TicketStatus[],
): Map<string, number> => {
  if (!completedAt) return new Map();
  const end = completedAt.getTime();
  const order = statuses.map(({ id }) => id);
  const entries = dates
    .map(({ statusId, gotAt }) => ({ statusId, at: gotAt.getTime() }))
    .filter(({ statusId, at }) => at <= end && order.includes(statusId))
    // On the same day, in the order of the statuses
    .sort(
      (a, b) =>
        a.at - b.at || order.indexOf(a.statusId) - order.indexOf(b.statusId),
    );
  return new Map(
    entries.map(({ statusId, at }, index) => [
      statusId,
      ((entries[index + 1]?.at ?? end) - at) / DAY,
    ]),
  );
};

/** How long the completed tickets were usually in each status: those that complete or cancel them aside. */
export const statusTimes = (chart: PlanningChart): StatusTimes => {
  const completed = chart.tickets.filter(
    ({ isHere, completedAt }) => isHere && completedAt,
  );
  const statuses = chart.statuses.filter(
    ({ isFinished, isCancelled, dateColumnId }) =>
      !isFinished && !isCancelled && dateColumnId,
  );
  const times = completed.map((ticket) => timesOf(ticket, statuses));
  const rows = statuses.map((status) => {
    const known = times.flatMap((it) => it.get(status.id) ?? []);
    return {
      status,
      median: known.length < MIN_TICKETS ? null : medianOf(known),
      count: known.length,
    };
  });
  const known = rows.filter(({ median }) => median !== null);
  const longest = known.reduce<StatusTime | undefined>(
    (best, it) => ((it.median ?? 0) > (best?.median ?? 0) ? it : best),
    undefined,
  );
  const isKnown = known.length >= 2;
  return {
    rows,
    completedCount: completed.length,
    isKnown,
    summary: !isKnown
      ? "Not enough completed tickets with dates yet"
      : longest
        ? `${longest.status.name} usually takes the longest: ${formatDays(longest.median ?? 0)}`
        : "Each status usually takes less than a day",
  };
};

/** E.g. "2.5 days", or "less than a day". */
export const formatDays = (days: number): string =>
  days < 1 ? "less than a day" : countOf(days, "day");
