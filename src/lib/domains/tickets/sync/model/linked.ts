import type { LinkedTicket, PickedTicket } from "./types";

const isSame = (a: PickedTicket, b: PickedTicket) =>
  a.id === b.id && a.pageId === b.pageId;

/** To tell apart those of a ticket that links to several pages. */
export const keyOf = ({ id, pageId }: PickedTicket): string =>
  `${id} ${pageId}`;

export const isPicked = (
  picked: readonly PickedTicket[],
  ticket: PickedTicket,
): boolean => picked.some((other) => isSame(other, ticket));

/** Those picked once `ticket` is, or isn't anymore: a page has one ticket at most, and a ticket has one page. */
export const togglePicked = (
  picked: readonly PickedTicket[],
  ticket: PickedTicket,
): PickedTicket[] => {
  if (isPicked(picked, ticket))
    return picked.filter((other) => !isSame(other, ticket));
  const { id, pageId } = ticket;
  return [
    ...picked.filter((other) => other.id !== id && other.pageId !== pageId),
    { id, pageId },
  ];
};

/** All those that can be picked together: the first one of each page, and the first page of each one. */
export const pickAll = (linked: readonly LinkedTicket[]): PickedTicket[] => {
  const used = new Set<string>();
  const picked: PickedTicket[] = [];
  for (const { id, pageId } of linked) {
    if (used.has(id) || used.has(pageId)) continue;
    used.add(id).add(pageId);
    picked.push({ id, pageId });
  }
  return picked;
};

/** How many tickets there are: one can link to several pages. */
export const countLinked = (linked: readonly LinkedTicket[]): number =>
  new Set(linked.map(({ id }) => id)).size;
