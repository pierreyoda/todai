import { createQuery, keepPreviousData } from "@tanstack/svelte-query";

import { calendarSearchQueryOptions } from "../api/queries";
import { type CalendarMatches, hasSearchWords } from "../model/search";

/** How long typing must pause before searching. */
const DEBOUNCE_MS = 150;
/** How long the matches are outdated before it's shown: fast searches would flicker. */
const SLOW_MS = 150;

// Kept while the app runs, e.g. when opening a found note, then coming back to the calendar
const kept = $state({ query: "" });

/**
 * The calendar's search, over the titles and the descriptions of the tickets, and the notes: bind a search field to
 * `query`, then show `matches` instead of the calendar while `active`. Must be created during component
 * initialization.
 *
 * Searches once typing pauses, showing the matches of the previous query meanwhile (`outdated`).
 */
export class CalendarSearch {
  /** `query` once typing paused. */
  #searched = $state(kept.query);
  readonly #results = createQuery(() => ({
    ...calendarSearchQueryOptions(this.#searched.trim()),
    enabled: hasSearchWords(this.#searched),
    placeholderData: keepPreviousData,
  }));
  readonly #outdated = $derived(
    this.#searched !== kept.query || this.#results.isFetching,
  );
  #slow = $state(false);

  constructor() {
    $effect(() => {
      const query = kept.query;
      const timeout = setTimeout(() => (this.#searched = query), DEBOUNCE_MS);
      return () => clearTimeout(timeout);
    });
    $effect(() => {
      if (!this.#outdated) return;
      const timeout = setTimeout(() => (this.#slow = true), SLOW_MS);
      return () => {
        clearTimeout(timeout);
        this.#slow = false;
      };
    });
  }

  get query(): string {
    return kept.query;
  }

  set query(query: string) {
    kept.query = query;
  }

  /** Whether `query` has words to search, rather than e.g. only spaces or punctuation. */
  get active(): boolean {
    return hasSearchWords(kept.query);
  }

  /** The query of `matches`, trimmed. */
  get searchedQuery(): string {
    return this.#searched.trim();
  }

  /** The matches of the last query searched; `undefined` until found, or if searching failed. */
  get matches(): CalendarMatches | undefined {
    // Not those of an earlier search, once the query was cleared then typed anew
    return hasSearchWords(this.#searched) ? this.#results.data : undefined;
  }

  /** Whether `matches` are about to change: the query changed since, or is being searched. */
  get outdated(): boolean {
    return this.#outdated;
  }

  /** Whether they have been for a while: worth telling. */
  get slow(): boolean {
    return this.#slow;
  }

  get error(): Error | null {
    return this.#results.error;
  }

  clear() {
    kept.query = "";
  }
}
