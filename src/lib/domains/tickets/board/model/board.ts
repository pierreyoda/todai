import { dateToTodaiDate, formatDay } from "#core/time";
import { formatTime } from "#shared/utils/timestamps.ts";
import { reorderTickets, sameOrder } from "../../model/order";
import type { Placement, Ticket } from "../../model/types";

/** The board's columns, from left to right: a ticket is in exactly one of them (see `columnOf`). */
export const BOARD_COLUMNS = ["todo", "urgent", "doing", "done"] as const;
export type BoardColumn = (typeof BOARD_COLUMNS)[number];

export const COLUMN_TITLES: Record<BoardColumn, string> = {
  todo: "To-Do",
  urgent: "Urgent",
  doing: "Doing",
  done: "Done",
};

/** What decides a ticket's column. */
type BoardState = Pick<Ticket, "completed" | "urgent" | "startedAt">;

/**
 * The column of `ticket`: Done once completed, whatever else; else Doing once started; else Urgent if flagged; else
 * To-Do. Completing a ticket keeps its flag and when it was started, so that reopened, it's back where it was.
 */
export const columnOf = ({
  completed,
  urgent,
  startedAt,
}: BoardState): BoardColumn => {
  if (completed) return "done";
  if (startedAt) return "doing";
  return urgent ? "urgent" : "todo";
};

/** `tickets` (those of a view, in display order) by column, each in that order. */
export const boardColumns = <T extends BoardState>(
  tickets: readonly T[],
): Record<BoardColumn, T[]> => {
  const columns: Record<BoardColumn, T[]> = {
    todo: [],
    urgent: [],
    doing: [],
    done: [],
  };
  for (const ticket of tickets) columns[columnOf(ticket)].push(ticket);
  return columns;
};

/** What `update_ticket` changes of a ticket dropped on a column, from another one. */
export type ColumnChanges = {
  completed: boolean;
  urgent?: boolean;
  started?: boolean;
};

/**
 * To-Do and Urgent clear the flag or set it, and unstart the ticket; Doing starts it, keeping its flag; Done completes
 * it, keeping both. Any column but Done reopens it.
 */
const COLUMN_CHANGES: Record<BoardColumn, ColumnChanges> = {
  todo: { completed: false, urgent: false, started: false },
  urgent: { completed: false, urgent: true, started: false },
  doing: { completed: false, started: true },
  done: { completed: true },
};

/**
 * Whether dropping the synced `ticket` on `column` would change what Notion decides of it: whether it's completed, and
 * started unless its page can't tell.
 */
export const isDecidedByNotion = (
  ticket: BoardState & Pick<Ticket, "notion">,
  column: BoardColumn,
): boolean => {
  if (!ticket.notion) return false;
  const { completed, started } = COLUMN_CHANGES[column];
  return (
    completed !== ticket.completed ||
    (ticket.notion.decides.progress &&
      started !== undefined &&
      started !== !!ticket.startedAt)
  );
};

/** Where `ticket` can be moved without dragging it, from left to right: the columns but its own. */
export const otherColumns = (ticket: BoardState): BoardColumn[] =>
  BOARD_COLUMNS.filter((column) => column !== columnOf(ticket));

/** Next to which ticket, and on which side, as `reorder_ticket` takes it. */
type Neighbor = { targetId: Ticket["id"]; placement: Placement };

/** Where a ticket is dropped: on `column`, next to one of its cards (`next`) if dropped on it. */
export type BoardDrop = { column: BoardColumn; next?: Neighbor };

/** How a drop moves a ticket: what changes if it leaves its column, and what it's put next to if its place changes. */
export type BoardMove = { changes?: ColumnChanges; next?: Neighbor };

/**
 * How dropping ticket `id` moves it among `tickets` (those of a view, in display order): next to the card it's dropped
 * on, else after the column's last one. Columns show their tickets in the view's order, as the list shows its
 * completed ones apart: it's only reordered in the view if its place in the column changes, and otherwise keeps it
 * (e.g. in an empty column). Without `reorder` (e.g. while a search hides some of them, among which it could land), it
 * always keeps it.
 *
 * `null` if it changes nothing (e.g. dropped back where it was), or if it isn't among `tickets`.
 */
export const planDrop = (
  tickets: readonly Ticket[],
  id: Ticket["id"],
  { column, next }: BoardDrop,
  { reorder = true }: { reorder?: boolean } = {},
): BoardMove | null => {
  const ticket = tickets.find((other) => other.id === id);
  if (!ticket) return null;
  const changes =
    columnOf(ticket) === column ? undefined : COLUMN_CHANGES[column];
  const neighbor = reorder ? (next ?? lastOf(tickets, column, id)) : null;
  /** The column once it's dropped there, in the view's order. */
  const inColumn = (view: readonly Ticket[]) =>
    view.filter((other) => other.id === id || columnOf(other) === column);
  // Not when dropped on itself, nor right after the card before it: that would only reorder it among other columns
  const moves =
    !!neighbor &&
    !sameOrder(
      inColumn(tickets),
      inColumn(
        reorderTickets(tickets, id, neighbor.targetId, neighbor.placement),
      ),
    );
  if (!changes && !moves) return null;
  return { changes, next: moves ? neighbor : undefined };
};

/** After the last ticket of `column` but `id`, if any. */
const lastOf = (
  tickets: readonly Ticket[],
  column: BoardColumn,
  id: Ticket["id"],
): Neighbor | null => {
  const last = tickets.findLast(
    (ticket) => ticket.id !== id && columnOf(ticket) === column,
  );
  return last ? { targetId: last.id, placement: "after" } : null;
};

/**
 * `tickets` once ticket `id` is moved so at `now`, as `update_ticket` then `reorder_ticket` store it: to show it right
 * away. `tickets` itself is left unchanged.
 */
export const applyMove = (
  tickets: readonly Ticket[],
  id: Ticket["id"],
  { changes, next }: BoardMove,
  now: Date,
): Ticket[] => {
  const changed = tickets.map((ticket) =>
    ticket.id === id && changes ? withChanges(ticket, changes, now) : ticket,
  );
  return next
    ? reorderTickets(changed, id, next.targetId, next.placement)
    : changed;
};

const withChanges = (
  ticket: Ticket,
  { completed, urgent, started }: ColumnChanges,
  now: Date,
): Ticket => ({
  ...ticket,
  completed,
  // Only when it changes, as `update_ticket` does
  completedAt:
    completed === ticket.completed
      ? ticket.completedAt
      : completed
        ? now
        : undefined,
  urgent: urgent ?? ticket.urgent,
  // Started twice, it keeps when it was first
  startedAt:
    started === undefined
      ? ticket.startedAt
      : started
        ? (ticket.startedAt ?? now)
        : undefined,
});

/** When a ticket in Doing was started: its time if on `now`'s day, else its day. E.g. "10:42", or "Fri 16". */
export const formatStarted = (startedAt: Date, now: Date): string => {
  const day = dateToTodaiDate(startedAt);
  return day === dateToTodaiDate(now) ? formatTime(startedAt) : formatDay(day);
};
