import type { Sprint } from "../model/types";
import { Dismissals } from "./dismissals.svelte";

/** The sprints whose tickets the user chose not to sync when it was offered, on this machine: the switch stays on their page. */
class SprintSyncOffers {
  readonly #declined = new Dismissals("todai:sprint-sync-offers-declined");

  isDeclined(id: Sprint["id"]): boolean {
    return this.#declined.has(id);
  }

  decline(id: Sprint["id"]) {
    this.#declined.add(id);
  }
}

export const sprintSyncOffers = new SprintSyncOffers();
