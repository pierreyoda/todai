import type { SprintOffer, Ticket } from "./types";

type SprintId = SprintOffer["sprintId"];

/** What's left of a sprint that ended, offered for the next one on its own. */
export type SprintEnd = { from: SprintId; to: SprintId };

/** The tickets of `offers` for the sprint `sprintId`. */
export const offeredFor = (
  offers: readonly SprintOffer[],
  sprintId: SprintId | undefined,
): readonly Ticket[] =>
  offers.find((offer) => offer.sprintId === sprintId)?.tickets ?? [];

/** `offers`, without the tickets that the offer at the `end` of a sprint already counts. */
export const withoutEnd = (
  offers: readonly SprintOffer[],
  end: SprintEnd | undefined,
): SprintOffer[] =>
  offers
    .map((offer) =>
      offer.sprintId === end?.to
        ? {
            ...offer,
            tickets: offer.tickets.filter(
              ({ sprintId }) => sprintId !== end.from,
            ),
          }
        : offer,
    )
    .filter(({ tickets }) => tickets.length > 0);

/** `tickets` by the sprint they're in, for each to go back there: `null` for none, or for one not in `known`. */
export const bySprint = (
  tickets: readonly Ticket[],
  known: readonly { id: SprintId }[],
): { sprintId: SprintId | null; tickets: Ticket[] }[] => {
  const groups = new Map<SprintId | null, Ticket[]>();
  for (const ticket of tickets) {
    const isKnown = known.some(({ id }) => id === ticket.sprintId);
    const sprintId = isKnown ? ticket.sprintId : null;
    groups.set(sprintId, [...(groups.get(sprintId) ?? []), ticket]);
  }
  return [...groups].map(([sprintId, tickets]) => ({ sprintId, tickets }));
};
