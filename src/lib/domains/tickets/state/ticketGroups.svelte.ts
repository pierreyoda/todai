import type { Ticket, TicketScope } from "../model/types";

/** How many tickets are shown at first, then with each "Show more". */
export const GROUP_SIZE = 50;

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

  constructor(getAll: () => readonly Ticket[]) {
    this.#all = getAll;
  }

  readonly shown = $derived.by(() => this.#all().slice(0, this.#limit));
  readonly hiddenCount = $derived.by(() =>
    Math.max(0, this.#all().length - this.#limit),
  );

  showMore() {
    this.#limit += GROUP_SIZE;
  }
}
