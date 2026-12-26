import { typicalWeight } from "#domains/planning";
import type { ChartTicket, PlanningChart, Unit } from "./types";

/** What the tickets weigh together at some time. */
export type Totals = {
  /** Those that are to be done. */
  scope: number;
  completed: number;
  /** Those that are almost done, or completed. */
  almostDone: number;
};

/** A ticket that isn't cancelled, with what it weighs and when it was in the sprint or in the chantier. */
export type WeighedTicket = ChartTicket & {
  size: number;
  /** In milliseconds, as its other times: `to` excluded. */
  periods: { from: number; to: number }[];
  completed: number | null;
  almostDone: number | null;
};

/** The tickets of `chart` that count in its scope, as of `now`. */
export type Scope = { now: number; unit: Unit; tickets: WeighedTicket[] };

/** `date` in milliseconds: nothing is later than now, by the clock of a teammate for instance. */
const timeOf = (date: Date | null, now: number): number | null =>
  date && Math.min(date.getTime(), now);

/** When `ticket` was in the sprint or in the chantier: since its creation if nothing tells when it entered. */
const periodsOf = (ticket: ChartTicket, now: number) => {
  const created = Math.min(ticket.createdAt.getTime(), now);
  const periods = ticket.stays.map(({ joinedAt, leftAt }) => ({
    from: timeOf(joinedAt, now) ?? created,
    // It tells whether the ticket is there, whatever its last stay
    to: leftAt?.getTime() ?? (ticket.isHere ? Number.POSITIVE_INFINITY : now),
  }));
  const isIn = periods.some(({ to }) => to > now);
  if (ticket.isHere && !isIn)
    periods.push({ from: created, to: Number.POSITIVE_INFINITY });
  return periods;
};

/**
 * What the tickets of `chart` weigh: with the same rules as the progress of the header, that of those that are there. The
 * cancelled ones are never in it, even before they were.
 */
export const createScope = (chart: PlanningChart, at: Date): Scope => {
  const now = at.getTime();
  const here = chart.tickets.filter(({ isHere }) => isHere);
  const typical = typicalWeight(here);
  const unit = here.some(({ weight }) => weight !== null)
    ? "points"
    : "tickets";
  return {
    now,
    unit,
    tickets: chart.tickets
      .filter(({ state }) => state !== "cancelled")
      .map((ticket) => ({
        ...ticket,
        size: unit === "tickets" ? 1 : (ticket.weight ?? typical),
        periods: periodsOf(ticket, now),
        completed: timeOf(ticket.completedAt, now),
        almostDone: timeOf(ticket.almostDoneAt, now),
      })),
  };
};

/** What `tickets` weigh together. */
export const sizeOf = (tickets: readonly { size: number }[]): number =>
  tickets.reduce((sum, { size }) => sum + size, 0);

/** The totals at `time`, included: those of the header at `scope.now`. */
export const totalsAt = ({ tickets }: Scope, time: number): Totals => {
  const inIt = tickets.filter(({ periods }) =>
    periods.some(({ from, to }) => from <= time && time < to),
  );
  const by = (at: "completed" | "almostDone") =>
    sizeOf(inIt.filter((it) => (it[at] ?? Number.POSITIVE_INFINITY) <= time));
  return {
    scope: sizeOf(inIt),
    completed: by("completed"),
    almostDone: by("almostDone"),
  };
};

/** The totals just before `time`, e.g. at the end of the day that ends then. */
export const totalsBefore = (scope: Scope, time: number): Totals =>
  totalsAt(scope, time - 1);
