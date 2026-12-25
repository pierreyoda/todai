import type { UUID } from "node:crypto";
import type { TeamPerson } from "#domains/people";
import type { Chantier } from "#domains/planning";
import { groupBy } from "#shared/utils/groupBy.ts";
import { inProgressOf, keptOf, summaryOf } from "./recap";
import type { ChantierGroup, RecapColumn, RecapTicket, Summary } from "./types";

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
    return held ? [{ chantier, tickets: held, ...summaryOf(held) }] : [];
  });
};

/** Those of the user, then those that the synced sprints added, then the lack of any. */
const byKind = <Item extends Pick<ChantierGroup, "chantier">>(
  items: readonly Item[],
): Item[] => [
  ...items.filter(({ chantier }) => chantier && !chantier.fromSprint),
  ...items.filter(({ chantier }) => chantier?.fromSprint),
  ...items.filter(({ chantier }) => !chantier),
];

/** `groups` with only their tickets in progress, though their summary stays the same. */
const onlyInProgress = (groups: readonly ChantierGroup[]): ChantierGroup[] =>
  groups
    .filter(({ counts }) => counts.inProgress > 0)
    .map((group) => ({ ...group, tickets: inProgressOf(group.tickets) }));

/** The cards of a column: first those with the most tickets in progress, of each kind. */
export const chantierCards = (
  tickets: readonly RecapTicket[],
  chantiers: ChantiersById,
  isOnlyInProgress = false,
): ChantierCards => {
  const all = groupByChantier(tickets, chantiers);
  const groups = (isOnlyInProgress ? onlyInProgress(all) : all).sort(
    (a, b) => b.counts.inProgress - a.counts.inProgress,
  );
  const isFinished = ({ chantier, counts }: ChantierGroup) =>
    !!chantier && counts.toDo + counts.inProgress === 0;
  const left = groups.filter((group) => !isFinished(group));
  const listed = left.filter(({ chantier }) => !chantier?.isDismissed);
  return {
    cards: byKind(listed),
    dismissed: left.filter(({ chantier }) => chantier?.isDismissed),
    finished: groups.filter(isFinished),
  };
};

/** Who has tickets of each chantier, in the order of the columns. */
export const peopleByChantier = (
  columns: readonly RecapColumn[],
): ReadonlyMap<UUID, TeamPerson[]> => {
  const people = new Map<UUID, TeamPerson[]>();
  for (const { person, tickets } of columns) {
    if (!person) continue;
    for (const id of new Set(keptOf(tickets).map((it) => it.chantierId))) {
      if (id) people.set(id, [...(people.get(id) ?? []), person]);
    }
  }
  return people;
};

/** What everyone does in a chantier, or without any (`null`). */
export type ChantierRow = {
  chantier: Chantier | null;
  /** What each column has of it, in their order: `null` for nothing. */
  cells: (Summary | null)[];
  /** How many people have some of it. */
  people: number;
};

/** The grid of who does what: first the chantiers with the most people, of each kind. */
export const chantierRows = (
  columns: readonly RecapColumn[],
  chantiers: ChantiersById,
  isOnlyInProgress = false,
): { rows: ChantierRow[]; dismissed: ChantierRow[] } => {
  const held = columns.map(
    ({ tickets }) =>
      new Map(
        groupByChantier(tickets, chantiers).map((it) => [it.chantier, it]),
      ),
  );
  const rows = [...chantiers.values(), null]
    .map((chantier) => {
      const cells = held.map((groups) => {
        const group = groups.get(chantier);
        return group && !(isOnlyInProgress && group.counts.inProgress === 0)
          ? group
          : null;
      });
      return {
        chantier,
        cells,
        people: cells.filter(
          (cell, index) =>
            cell && cell.progress.count > 0 && columns[index]?.person,
        ).length,
        inProgress: cells.reduce(
          (sum, it) => sum + (it?.counts.inProgress ?? 0),
          0,
        ),
      };
    })
    .filter(({ cells }) => cells.some(Boolean))
    .sort((a, b) => b.people - a.people || b.inProgress - a.inProgress);
  return {
    rows: byKind(rows.filter(({ chantier }) => !chantier?.isDismissed)),
    dismissed: rows.filter(({ chantier }) => chantier?.isDismissed),
  };
};
