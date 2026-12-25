import { Dismissals } from "#shared/utils/dismissals.svelte.ts";
import type { Chantier } from "../model/types";

/** Again each time it's finished, if it was open again meanwhile. */
const keyOf = ({ id, completedAt }: Chantier) =>
  `${id}:${completedAt?.getTime() ?? ""}`;

/** The chantiers finished in Notion with incomplete tickets that the user knows about, on this machine. */
class FinishedNotices {
  readonly #closed = new Dismissals("todai:finished-chantiers-closed");

  isShown(chantier: Chantier): boolean {
    return (
      !!chantier.notion &&
      !!chantier.completedAt &&
      chantier.completedCount < chantier.count &&
      !this.#closed.has(keyOf(chantier))
    );
  }

  close(chantier: Chantier) {
    this.#closed.add(keyOf(chantier));
  }
}

export const finishedNotices = new FinishedNotices();
