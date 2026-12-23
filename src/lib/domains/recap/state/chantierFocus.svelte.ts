import type { UUID } from "node:crypto";

/** The chantier that stands out in all the columns: the one the user picked, or else the one under the pointer. */
export class ChantierFocus {
  #hovered = $state<UUID | null>(null);
  #pinned = $state<UUID | null>(null);
  #getIds: () => ReadonlySet<UUID>;

  /** `getIds` gives the chantiers that are shown: no other one can stand out. */
  constructor(getIds: () => ReadonlySet<UUID>) {
    this.#getIds = getIds;
  }

  #shown(id: UUID | null): UUID | null {
    return id && this.#getIds().has(id) ? id : null;
  }

  readonly pinned = $derived.by(() => this.#shown(this.#pinned));
  readonly #current = $derived.by(
    () => this.pinned ?? this.#shown(this.#hovered),
  );

  /** Whether the chantier `id` gives way to another one, as do the tickets without one (`null`). */
  isFaded(id: UUID | null): boolean {
    return this.#current !== null && this.#current !== id;
  }

  /** `null` once the pointer leaves it. */
  hover(id: UUID | null) {
    this.#hovered = id;
  }

  /** Picks the chantier `id`, or lets it go if it already is. */
  toggle(id: UUID) {
    this.#pinned = this.pinned === id ? null : id;
  }

  clear() {
    this.#pinned = null;
  }
}
