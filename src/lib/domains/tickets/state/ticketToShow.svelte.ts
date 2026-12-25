import { tick, untrack } from "svelte";
import type { Day } from "#core/time";
import { reveal } from "#shared/ui/behaviors/reveal.ts";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import type { Ticket, TicketScope } from "../model/types";

/** A page that shows tickets among others. */
export type TicketPlace = TicketScope | { kind: "calendar"; day: Day };

const keyOf = (place: TicketPlace): string => {
  switch (place.kind) {
    case "sprint":
    case "chantier":
      return `${place.kind} ${place.id}`;
    case "day":
      return `day ${place.day}`;
    default:
      return place.kind;
  }
};

/** The ticket that a page is to show, as asked from elsewhere, e.g. from the command palette. */
class TicketToShow {
  #current = $state.raw<{ ticket: Ticket; place: TicketPlace }>();

  /** To be called once the page of `place` is there: it shows the ticket as soon as it can. */
  show(ticket: Ticket, place: TicketPlace) {
    this.#current = { ticket, place };
  }

  /** The one to show in `place`, if any. */
  in(place: TicketPlace): Ticket | undefined {
    return this.#current && keyOf(this.#current.place) === keyOf(place)
      ? this.#current.ticket
      : undefined;
  }

  /** The one to show in the calendar, if any, on a day. */
  get inCalendar(): { ticket: Ticket; day: Day } | undefined {
    const { ticket, place } = this.#current ?? {};
    return ticket && place?.kind === "calendar"
      ? { ticket, day: place.day }
      : undefined;
  }

  /** Whether `id` is the one to show, wherever it is. */
  is(id: Ticket["id"]): boolean {
    return this.#current?.ticket.id === id;
  }

  clear() {
    this.#current = undefined;
  }
}

export const ticketToShow = new TicketToShow();

/** Shows a ticket of the page to the user, once it's drawn. */
export const revealTicket = async (id: Ticket["id"]): Promise<void> => {
  await tick();
  const drawn = document.querySelectorAll<HTMLElement>(
    `main [data-ticket-id="${CSS.escape(id)}"]`,
  );
  // Not one of a part that's hidden
  const element = [...drawn].find((it) => it.checkVisibility());
  if (element) await reveal(element);
};

/** Tells that the page doesn't show a ticket that was asked for, and what to do about it. */
export const tellHidden = (
  { title }: Ticket,
  by: string,
  action: { label: string; onClick: () => void },
): number => toasts.show(`“${title}” is hidden by ${by}`, { action });

type TicketsShown = {
  scope: () => TicketScope;
  /** Whether it's known which tickets are shown. */
  isReady: () => boolean;
  /** All those of the view. */
  all: () => readonly Ticket[];
  /** Those that the filters keep. */
  filtered: () => readonly Ticket[];
  /** Those left without the statuses that the user hides. */
  shown: () => readonly Ticket[];
  clearFilters: () => void;
  configureStatuses: () => void;
};

/**
 * Shows the ticket that's asked for in a list or a board. If its filters hide it, tells so: only the user removes them, as
 * some are kept. Must be called during component initialization.
 */
export const createTicketReveal = (view: TicketsShown) => {
  let told: number | undefined;
  $effect(() => {
    const scope = view.scope();
    const ticket = ticketToShow.in(scope);
    if (!ticket || !view.isReady()) return;
    const isIn = (tickets: readonly Ticket[]) =>
      tickets.some(({ id }) => id === ticket.id);
    const [isThere, isKept, isShown] = [
      isIn(view.all()),
      isIn(view.filtered()),
      isIn(view.shown()),
    ];
    untrack(() => {
      ticketToShow.clear();
      if (isShown) {
        void revealTicket(ticket.id);
      } else if (isKept) {
        told = tellHidden(ticket, "its status", {
          label: "Configure",
          onClick: view.configureStatuses,
        });
      } else if (isThere) {
        told = tellHidden(ticket, "the filters", {
          label: "Show it",
          onClick: () => {
            view.clearFilters();
            ticketToShow.show(ticket, scope);
          },
        });
      }
    });
  });
  // There is nothing to do about it from another page
  $effect(() => () => {
    if (told !== undefined) toasts.dismiss(told);
  });
};
