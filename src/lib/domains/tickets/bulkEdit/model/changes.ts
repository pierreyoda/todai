import type { NotionOption } from "../../links/model/types";
import type { Ticket } from "../../model/types";
import { pageLinkOf, peopleOf } from "../../sync/model/synced";

/** How many tickets can be changed at once. */
export const MAX_CHANGES = 100;

/** A ticket to change, with what it has. */
export type TicketChange = {
  ticket: Ticket;
  /** `null` for none. */
  from: NotionOption | null;
};

/** What setting a column of some tickets to an option does, for the user to confirm. */
export type ChangePlan = {
  column: { id: string; name: string };
  to: NotionOption;
  changes: TicketChange[];
  /** They already have the option. */
  same: Ticket[];
  /** What they have isn't known yet: left as is. */
  unknown: Ticket[];
  /** How many tickets it completes in todai, and how many it reopens. */
  completes: number;
  reopens: number;
};

/** What a synced ticket has in the column `columnId`, as Notion last told: `undefined` if it didn't. */
export const optionOf = (
  ticket: Pick<Ticket, "notion" | "links">,
  columnId: string,
): NotionOption | null | undefined => {
  const snapshot = pageLinkOf(ticket)?.snapshot;
  if (snapshot?.type !== "notion_page") return undefined;
  const value = snapshot.columns?.find(
    ({ propertyId }) => propertyId === columnId,
  )?.value;
  return value?.kind === "status" || value?.kind === "select"
    ? (value.option ?? null)
    : undefined;
};

/** What decides whether the tickets are complete. */
export type Completion = {
  statusColumn: { id: string };
  finishedOptions: readonly { id: string }[];
};

export const planChanges = (
  tickets: readonly Ticket[],
  column: ChangePlan["column"],
  to: NotionOption,
  completion: Completion | null | undefined,
): ChangePlan => {
  const plan: ChangePlan = {
    column,
    to,
    changes: [],
    same: [],
    unknown: [],
    completes: 0,
    reopens: 0,
  };
  const isCompletion = completion?.statusColumn.id === column.id;
  const isFinished = !!completion?.finishedOptions.some(
    ({ id }) => id === to.id,
  );
  for (const ticket of tickets) {
    const from = optionOf(ticket, column.id);
    if (from === undefined) plan.unknown.push(ticket);
    else if (from?.id === to.id) plan.same.push(ticket);
    else {
      plan.changes.push({ ticket, from });
      if (isCompletion && isFinished && !ticket.completed) plan.completes++;
      if (isCompletion && !isFinished && ticket.completed) plan.reopens++;
    }
  }
  return plan;
};

/** Its unique ID in Notion, e.g. TOD-31, if it has one. */
export const uniqueIdOf = (
  ticket: Pick<Ticket, "notion" | "links">,
): string | undefined => {
  const link = pageLinkOf(ticket);
  return link?.snapshot?.type === "notion_page" && link.snapshot.uniqueId
    ? link.label
    : undefined;
};

/** The people that a ticket has in Notion, but the user, whose name there is `me`: `null` without any. */
export const describePeople = (
  ticket: Pick<Ticket, "notion" | "links">,
  me: string | undefined,
): string | null => {
  const people = peopleOf(ticket);
  const others = people.filter((name) => name !== me);
  if (others.length === 0) return null;
  const names = others.join(", ");
  return others.length < people.length ? `You, ${names}` : names;
};

/** Whether the options can be shown next to each other in a bar of this `width`, in pixels: else, in a menu. */
export const fitInBar = (
  names: readonly string[],
  columnName: string,
  width: number,
): boolean => {
  // The width of a character, on average, then what's around a name, and the other parts of the bar
  const text = [...names, columnName].join("").length * 7.5;
  return text + names.length * 44 + 340 <= width;
};
