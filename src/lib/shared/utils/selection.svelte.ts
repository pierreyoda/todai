import { SvelteSet } from "svelte/reactivity";

/** Several items of a list picked by the user, to act on them at once. */
export class Selection<Id extends string> {
  readonly #getListed: () => readonly Id[];
  readonly #picked = new SvelteSet<Id>();
  /** Where a range starts. */
  #last: Id | null = null;

  /** `getListed` gives the items that are shown, in their order: the others are never selected. */
  constructor(getListed: () => readonly Id[]) {
    this.#getListed = getListed;
  }

  readonly ids = $derived.by(() =>
    this.#getListed().filter((id) => this.#picked.has(id)),
  );

  has(id: Id): boolean {
    return this.#picked.has(id);
  }

  /** Whether all the items shown are. */
  get isAll(): boolean {
    return this.ids.length > 0 && this.ids.length === this.#getListed().length;
  }

  /** Selects the item, or not anymore: with all those since the last one if it's a `range`, e.g. with Shift. */
  toggle(id: Id, { range = false } = {}) {
    const listed = this.#getListed();
    const [from, to] = [this.#last, id]
      .map((end) => (end === null ? -1 : listed.indexOf(end)))
      .sort((a, b) => a - b);
    const ids = range && from >= 0 ? listed.slice(from, to + 1) : [id];
    this.#set(ids, !this.#picked.has(id));
    this.#last = id;
  }

  /** Selects all the items shown, or none if they all are. */
  toggleAll() {
    if (this.isAll) this.clear();
    else this.#set(this.#getListed(), true);
  }

  clear() {
    this.#picked.clear();
    this.#last = null;
  }

  #set(ids: readonly Id[], picked: boolean) {
    for (const id of ids) {
      if (picked) this.#picked.add(id);
      else this.#picked.delete(id);
    }
  }
}
