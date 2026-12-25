/** Enough for what's still shown of every workspace: older ones aren't anymore. */
const MAX_KEPT = 50;

/** What the user answered or closed for good, by ID, on this machine only: kept under `storageKey`. */
export class Dismissals {
  readonly #storageKey: string;
  #dismissed: string[];

  constructor(storageKey: string) {
    this.#storageKey = storageKey;
    this.#dismissed = $state(this.#read());
  }

  has(id: string): boolean {
    return this.#dismissed.includes(id);
  }

  add(id: string) {
    this.#dismissed = [...this.#dismissed, id].slice(-MAX_KEPT);
    try {
      localStorage.setItem(this.#storageKey, JSON.stringify(this.#dismissed));
    } catch {
      // Only until todai is restarted, then
    }
  }

  #read(): string[] {
    try {
      const stored: unknown = JSON.parse(
        localStorage.getItem(this.#storageKey) ?? "[]",
      );
      return Array.isArray(stored)
        ? stored.filter((id) => typeof id === "string")
        : [];
    } catch {
      return [];
    }
  }
}
