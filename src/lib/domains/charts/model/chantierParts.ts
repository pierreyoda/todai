import type { UUID } from "node:crypto";
import { type Chantier, type Progress, progressAmong } from "#domains/planning";
import { type Scope, sizeOf, type WeighedTicket } from "./scope";
import { countOf } from "./words";

/** The most chantiers that have a row of their own. */
const MAX_ROWS = 8;

export type ChantierPart = {
  key: string;
  label: string;
  /** `null` for those that have no row, and for the tickets without one. */
  chantier: Chantier | null;
  /** What its tickets weigh. */
  size: number;
  progress: Progress;
};

export type ChantierParts = { rows: ChantierPart[]; summary: string };

/** What the tickets of a sprint weigh in each of the `chantiers`: from the largest, then the others and those without one. */
export const chantierParts = (
  { tickets }: Scope,
  chantiers: readonly Chantier[],
): ChantierParts => {
  const here = tickets.filter(({ isHere }) => isHere);
  const groups = new Map<UUID, WeighedTicket[]>();
  const without: WeighedTicket[] = [];
  const known = new Map(chantiers.map((chantier) => [chantier.id, chantier]));
  for (const ticket of here) {
    // One that was deleted is ignored
    const id = ticket.chantierId;
    if (id === null || !known.has(id)) without.push(ticket);
    else groups.set(id, [...(groups.get(id) ?? []), ticket]);
  }
  const row = (
    key: string,
    label: string,
    some: readonly WeighedTicket[],
    chantier: Chantier | null = null,
  ): ChantierPart => ({
    key,
    label,
    chantier,
    size: sizeOf(some),
    progress: progressAmong(some, {
      stateOf: ({ state }) => state,
      // Not that of its row: what a ticket without a weight counts as depends on the whole sprint
      weightOf: ({ size }) => size,
    }),
  });
  const all = [...groups]
    .map(([id, some]) => {
      const chantier = known.get(id) as Chantier;
      return { row: row(id, chantier.name, some, chantier), some };
    })
    .sort(
      (a, b) =>
        b.row.size - a.row.size || a.row.label.localeCompare(b.row.label),
    );
  // A row for a single other one would tell less than its own
  const max = all.length === MAX_ROWS + 1 ? all.length : MAX_ROWS;
  const others = all.slice(max);
  return {
    rows: [
      ...all.slice(0, max).map((it) => it.row),
      ...(others.length > 0
        ? [
            row(
              "others",
              `${others.length} other chantiers`,
              others.flatMap((it) => it.some),
            ),
          ]
        : []),
      ...(without.length > 0 ? [row("none", "No chantier", without)] : []),
    ],
    summary:
      all.length === 0
        ? "No ticket has a chantier"
        : `${countOf(here.length - without.length, "ticket")} in ${countOf(all.length, "chantier")}`,
  };
};
