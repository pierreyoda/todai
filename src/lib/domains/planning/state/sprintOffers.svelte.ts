import type { Sprint } from "../model/types";

const STORAGE_KEY = "todai:sprint-offers-declined";
/** Enough for every workspace's last sprints: older ones aren't offered anymore (see `unfinishedSprint`). */
const MAX_KEPT = 50;

const readDeclined = (): string[] => {
  try {
    const stored: unknown = JSON.parse(
      localStorage.getItem(STORAGE_KEY) ?? "[]",
    );
    return Array.isArray(stored)
      ? stored.filter((id) => typeof id === "string")
      : [];
  } catch {
    return [];
  }
};

/** The ended sprints whose incomplete tickets the user chose to leave in them, on this machine. */
class SprintOffers {
  #declined = $state(readDeclined());

  isDeclined(id: Sprint["id"]): boolean {
    return this.#declined.includes(id);
  }

  decline(id: Sprint["id"]) {
    this.#declined = [...this.#declined, id].slice(-MAX_KEPT);
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(this.#declined));
    } catch {
      // Only until todai is restarted, then
    }
  }
}

export const sprintOffers = new SprintOffers();
