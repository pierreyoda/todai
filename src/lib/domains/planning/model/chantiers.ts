import type { Chantier } from "./types";

export const chantiersByState = (chantiers: readonly Chantier[]) => ({
  active: chantiers.filter(({ completedAt }) => !completedAt),
  completed: chantiers.filter(({ completedAt }) => !!completedAt),
});

/** Those a ticket can be part of: not the completed ones, unless it's already `selected`. */
export const chantierOptions = (
  chantiers: readonly Chantier[],
  selected: Chantier["id"] | null,
): Chantier[] =>
  chantiers.filter(({ id, completedAt }) => id === selected || !completedAt);
