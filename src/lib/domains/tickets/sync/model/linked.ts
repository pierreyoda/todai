import type { LinkedTicket } from "./types";

/** The IDs of the tickets picked once `ticket` is, or isn't anymore: a page has one at most. */
export const togglePicked = (
  picked: readonly string[],
  ticket: LinkedTicket,
  linked: readonly LinkedTicket[],
): string[] => {
  if (picked.includes(ticket.id))
    return picked.filter((id) => id !== ticket.id);
  const others = linked.filter(({ pageId }) => pageId === ticket.pageId);
  return [
    ...picked.filter((id) => !others.some((other) => other.id === id)),
    ticket.id,
  ];
};

/** The IDs of all those that can be picked together: the first one of each page. */
export const pickAll = (linked: readonly LinkedTicket[]): string[] => {
  const pages = new Set<string>();
  return linked
    .filter(({ pageId }) => !pages.has(pageId) && pages.add(pageId))
    .map(({ id }) => id);
};
