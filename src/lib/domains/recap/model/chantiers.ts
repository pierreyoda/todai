import type { UUID } from "node:crypto";
import type { Chantier } from "#domains/planning";
import { groupBy } from "#shared/utils/groupBy.ts";
import { countByStatus } from "./recap";
import type {
  ChantierGroup,
  RecapColumn,
  RecapPerson,
  RecapTicket,
} from "./types";

/** What someone does, by chantier. */
export type ChantierCards = {
  /** The user's chantiers, then those that the synced sprints added, then the tickets without any. */
  cards: ChantierGroup[];
  /** Those that the user dismissed. */
  dismissed: ChantierGroup[];
  /** Those with nothing left to do, whichever they are. */
  finished: ChantierGroup[];
};

/** The chantiers by ID, in their order. */
export type ChantiersById = ReadonlyMap<UUID, Chantier>;

export const chantiersById = (chantiers: readonly Chantier[]): ChantiersById =>
  new Map(chantiers.map((chantier) => [chantier.id, chantier]));

/** The chantier of `ticket`, if it still exists. */
export const chantierOf = (
  { chantierId }: Pick<RecapTicket, "chantierId">,
  chantiers: ChantiersById,
): Chantier | null => (chantierId && chantiers.get(chantierId)) || null;

/** `tickets` by chantier, in the order of `chantiers`. */
export const groupByChantier = (
  tickets: readonly RecapTicket[],
  chantiers: ChantiersById,
): ChantierGroup[] => {
  const byChantier = groupBy(tickets, (it) => chantierOf(it, chantiers));
  return [...chantiers.values(), null].flatMap((chantier) => {
    const held = byChantier.get(chantier);
    return held
      ? [{ chantier, tickets: held, counts: countByStatus(held) }]
      : [];
  });
};

/** The cards of a column: first those with the most tickets in progress, of each kind. */
export const chantierCards = (
  tickets: readonly RecapTicket[],
  chantiers: ChantiersById,
): ChantierCards => {
  const groups = groupByChantier(tickets, chantiers).sort(
    (a, b) => b.counts.inProgress - a.counts.inProgress,
  );
  const isFinished = ({ chantier, counts }: ChantierGroup) =>
    !!chantier && counts.toDo + counts.inProgress === 0;
  const left = groups.filter((group) => !isFinished(group));
  const listed = left.filter(({ chantier }) => !chantier?.isDismissed);
  return {
    cards: [
      ...listed.filter(({ chantier }) => chantier && !chantier.fromSprint),
      ...listed.filter(({ chantier }) => chantier?.fromSprint),
      ...listed.filter(({ chantier }) => !chantier),
    ],
    dismissed: left.filter(({ chantier }) => chantier?.isDismissed),
    finished: groups.filter(isFinished),
  };
};

/** Who has tickets of each chantier, in the order of the columns. */
export const peopleByChantier = (
  columns: readonly RecapColumn[],
): ReadonlyMap<UUID, RecapPerson[]> => {
  const people = new Map<UUID, RecapPerson[]>();
  for (const { person, tickets } of columns) {
    if (!person) continue;
    for (const id of new Set(tickets.map(({ chantierId }) => chantierId))) {
      if (id) people.set(id, [...(people.get(id) ?? []), person]);
    }
  }
  return people;
};
