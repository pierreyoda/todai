import { untrack } from "svelte";
import type { Ticket, TicketScope } from "../model/types";
import { ticketToShow } from "./ticketToShow.svelte";

/** How many tickets are shown at first, then with each "Show more". */
export const GROUP_SIZE = 50;
/** How many are drawn at once when others take their place: enough to fill a page. The rest follows, frame by frame. */
export const FIRST_DRAWN = 12;

/**
 * Whether a list or a column of `scope` can hide those left to do too: a synced chantier or sprint can have hundreds of
 * them. The other views only have the user's.
 */
export const isLong = ({ kind }: TicketScope): boolean =>
  kind === "chantier" || kind === "sprint";

/**
 * The first tickets of a view, until more are asked for: a chantier synced with Notion can have more than a thousand of
 * them, too many to show at once.
 */
export class TicketGroups {
  readonly #all: () => readonly Ticket[];
  #limit = $state(GROUP_SIZE);
  #drawn = $state(Number.POSITIVE_INFINITY);

  /**
   * `getFilter()` tells what the tickets are filtered by: once it changes, most of them are others. Must then be called
   * during component initialization. It also shows enough of them for the one that's asked for (see `ticketToShow`).
   */
  constructor(
    getAll: () => readonly Ticket[],
    getFilter?: () => string | undefined,
  ) {
    this.#all = getAll;
    if (!getFilter) return;
    let last = getFilter();
    // Before they're drawn
    $effect.pre(() => {
      const filter = getFilter();
      if (filter === last) return;
      last = filter;
      return untrack(() => this.#drawByFrame());
    });
    $effect.pre(() => {
      const index = getAll().findIndex(({ id }) => ticketToShow.is(id));
      if (index >= 0) untrack(() => this.#showUpTo(index));
    });
  }

  #drawByFrame() {
    this.#drawn = FIRST_DRAWN;
    let frame = 0;
    const drawMore = () => {
      this.#drawn += FIRST_DRAWN;
      if (this.#drawn < Math.min(this.#limit, this.#all().length)) next();
      else this.#drawn = Number.POSITIVE_INFINITY;
    };
    const next = () => {
      // Once the browser showed the last ones
      frame = requestAnimationFrame(() => {
        frame = requestAnimationFrame(drawMore);
      });
    };
    next();
    return () => cancelAnimationFrame(frame);
  }

  readonly shown = $derived.by(() =>
    this.#all().slice(0, Math.min(this.#limit, this.#drawn)),
  );
  readonly hiddenCount = $derived.by(() =>
    Math.max(0, this.#all().length - this.#limit),
  );

  #showUpTo(index: number) {
    this.#limit = Math.max(
      this.#limit,
      Math.ceil((index + 1) / GROUP_SIZE) * GROUP_SIZE,
    );
    this.#drawn = Number.POSITIVE_INFINITY;
  }

  showMore() {
    this.#limit += GROUP_SIZE;
  }
}
