import {
  avatarOf,
  type HeldTickets,
  type PeopleFilter,
  type PeopleTickets,
} from "#domains/people";
import type { Chantier } from "./types";
import {
  type LitShares,
  litShares,
  typicalWeight,
  withWeights,
} from "./weights";

/** Tickets of a chantier, with who has them. */
export type ChantierTickets = PeopleTickets & HeldTickets;

/** Those of each of `chantiers`, without the dismissed ones: they weigh the same as in its progress. */
export const ticketsByChantier = (
  tickets: readonly PeopleTickets[],
  chantiers: readonly Pick<Chantier, "id" | "isDismissed">[],
): Map<Chantier["id"], ChantierTickets[]> => {
  const groups = new Map<string, PeopleTickets[]>(
    chantiers.flatMap(({ id, isDismissed }) =>
      isDismissed ? [] : [[id, []] as const],
    ),
  );
  for (const alike of tickets)
    if (alike.chantierId) groups.get(alike.chantierId)?.push(alike);
  return new Map(
    [...groups].map(([id, group]) => [
      id as Chantier["id"],
      withWeights(group, typicalWeight(group)),
    ]),
  );
};

/** Who works on a chantier, as its row shows them. */
export type ChantierPeople = {
  /** Those of the team, for an `AvatarStack`. */
  teammates: (ReturnType<typeof avatarOf> & { faded: boolean })[];
  /** Of those who are pressed, if some are. */
  pressed?: { count: number; lit: LitShares };
};

const isKept = ({ state }: Pick<PeopleTickets, "state">): boolean =>
  state !== "cancelled";

export const peopleOfChantier = (
  tickets: readonly ChantierTickets[],
  filter: Pick<
    PeopleFilter,
    "teammatesOf" | "isActive" | "isShown" | "isPersonPressed"
  >,
): ChantierPeople => ({
  teammates: filter.teammatesOf(tickets.filter(isKept)).map((person) => ({
    ...avatarOf(person),
    faded: filter.isActive && !filter.isPersonPressed(person),
  })),
  pressed: filter.isActive
    ? {
        count: tickets
          .filter((alike) => isKept(alike) && filter.isShown(alike))
          .reduce((sum, { count }) => sum + count, 0),
        lit: litShares(tickets, filter.isShown, {
          stateOf: ({ state }) => state,
          weightOf: ({ weight }) => weight,
          countOf: ({ count }) => count,
        }),
      }
    : undefined,
});
