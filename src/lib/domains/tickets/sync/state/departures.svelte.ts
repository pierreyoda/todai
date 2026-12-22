import { SvelteMap } from "svelte/reactivity";
import type { Departures } from "../model/types";

/** The tickets that left each chantier in Notion, until the user knows: a later refresh doesn't tell them again. */
class TicketDepartures {
  readonly #left = new SvelteMap<string, Departures>();

  of(chantierId: string): Departures {
    return this.#left.get(chantierId) ?? { deleted: 0, kept: 0 };
  }

  add(chantierId: string, { deleted, kept }: Departures) {
    if (deleted + kept === 0) return;
    const before = this.of(chantierId);
    this.#left.set(chantierId, {
      deleted: before.deleted + deleted,
      kept: before.kept + kept,
    });
  }

  close(chantierId: string) {
    this.#left.delete(chantierId);
  }
}

export const ticketDepartures = new TicketDepartures();
