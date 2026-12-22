import { BOARD_COLUMNS, columnOf } from "../board/model/board";
import { statusNameOf } from "../sync/model/synced";
import type { TicketStatus } from "../sync/model/types";
import type { Ticket } from "./types";

/** How the tickets of a chantier or of a sprint are sorted: `manual` is the order of the workspace, changed by dragging them. */
export const TICKET_SORTS = ["manual", "title", "status"] as const;
export type TicketSort = (typeof TICKET_SORTS)[number];

export const SORT_LABELS: Record<TicketSort, string> = {
  manual: "My order",
  title: "Title",
  status: "Status",
};

/** "Ticket 2" is before "Ticket 10", whatever the case and the accents. */
const titles = new Intl.Collator(undefined, {
  numeric: true,
  sensitivity: "base",
});

/**
 * `tickets` (those of a view, in its order) sorted by `sort`: this order is kept between equal ones. By status, it's in
 * the order of `statuses`, then those without any of them, by column of the board.
 */
export const sortTickets = (
  tickets: readonly Ticket[],
  sort: TicketSort,
  statuses: readonly TicketStatus[],
): readonly Ticket[] => {
  if (sort === "manual") return tickets;
  if (sort === "title")
    return tickets.toSorted((a, b) => titles.compare(a.title, b.title));
  const ranks = new Map(statuses.map(({ name }, index) => [name, index]));
  const rankOf = (ticket: Ticket) =>
    ranks.get(statusNameOf(ticket) ?? "") ??
    statuses.length + BOARD_COLUMNS.indexOf(columnOf(ticket));
  return tickets
    .map((ticket) => ({ ticket, rank: rankOf(ticket) }))
    .sort((a, b) => a.rank - b.rank)
    .map(({ ticket }) => ticket);
};

/** The ones of `tickets` whose status isn't hidden in `statuses`. */
export const withoutHidden = (
  tickets: readonly Ticket[],
  statuses: readonly TicketStatus[],
): readonly Ticket[] => {
  const hidden = new Set(
    statuses.filter(({ isHidden }) => isHidden).map(({ name }) => name),
  );
  if (hidden.size === 0) return tickets;
  return tickets.filter((ticket) => !hidden.has(statusNameOf(ticket) ?? ""));
};
