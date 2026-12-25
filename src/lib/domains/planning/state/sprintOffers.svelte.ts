import { Dismissals } from "#shared/utils/dismissals.svelte.ts";
import type { Sprint } from "../model/types";

/** The ended sprints whose incomplete tickets the user chose to leave in them, on this machine. */
class SprintOffers {
  readonly #declined = new Dismissals("todai:sprint-offers-declined");

  isDeclined(id: Sprint["id"]): boolean {
    return this.#declined.has(id);
  }

  decline(id: Sprint["id"]) {
    this.#declined.add(id);
  }
}

export const sprintOffers = new SprintOffers();
