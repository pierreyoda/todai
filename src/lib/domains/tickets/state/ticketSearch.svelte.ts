import type { Tag } from "#domains/tags";
import {
  createTicketSearch,
  filterTickets,
  type TicketSearchMatches,
} from "../model/search";
import type { Ticket } from "../model/types";

/**
 * Fuzzy search over `getTickets()`, by their title, the names of their tags (from `getTags()`), and their description:
 * bind a search field to `query`, then `filter` the tickets to show. Pages keep their own order and grouping.
 *
 * ```ts
 * const search = new TicketSearch(() => tickets.data ?? [], () => tags);
 * const shownTickets = $derived(search.filter(tickets.data ?? []));
 * ```
 */
export class TicketSearch {
  query = $state("");

  readonly #getTickets: () => readonly Ticket[];
  readonly #getTags: () => readonly Tag[];
  // Indexed again when the tickets or the tags change, e.g. after an edit or a tag renaming
  readonly #search = $derived.by(() =>
    createTicketSearch(this.#getTickets(), this.#getTags()),
  );
  /** The matching tickets by ID, `null` while `query` is blank. */
  readonly matches: TicketSearchMatches = $derived(this.#search(this.query));

  constructor(
    getTickets: () => readonly Ticket[],
    getTags: () => readonly Tag[],
  ) {
    this.#getTickets = getTickets;
    this.#getTags = getTags;
  }

  /** Whether `query` filters the tickets, i.e. isn't blank. */
  get active(): boolean {
    return this.matches !== null;
  }

  /** The matching ones of `tickets`, in their own order; all of them while inactive. */
  filter(tickets: readonly Ticket[]): readonly Ticket[] {
    return filterTickets(tickets, this.matches);
  }

  clear() {
    this.query = "";
  }
}
