import { SvelteMap } from "svelte/reactivity";
import type { Departures } from "../model/types";

/** The tickets that left each chantier or sprint in Notion, until the user knows: a later refresh doesn't tell them again. */
class TicketDepartures {
  readonly #left = new SvelteMap<string, Departures>();

  of(id: string): Departures {
    return this.#left.get(id) ?? { deleted: 0, kept: 0 };
  }

  add(id: string, { deleted, kept }: Departures) {
    if (deleted + kept === 0) return;
    const before = this.of(id);
    this.#left.set(id, {
      deleted: before.deleted + deleted,
      kept: before.kept + kept,
    });
  }

  close(id: string) {
    this.#left.delete(id);
  }
}

export const ticketDepartures = new TicketDepartures();
