import { createQuery } from "@tanstack/svelte-query";
import type { Attachment } from "svelte/attachments";
import { on } from "svelte/events";
import { spotAmong } from "#domains/planning";
import { createWeighing } from "../model/people";
import { sortTickets } from "../model/sorting";
import type { Ticket, TicketScope } from "../model/types";
import { ticketStatusesQueryOptions } from "../sync/api/queries";
import { sortOf } from "./ticketSorting.svelte";

/** Set on what shows a ticket, in a list or a board, with its ID. */
const TICKET = "[data-ticket-id]";

/**
 * The ticket under the pointer, or that the keyboard is on, among the `getTickets` of a view. Must be called during
 * component initialization.
 *
 * `isShown` tells which ones the view shows, if they're not all of them.
 */
export const createPointedTicket = (
  getScope: () => TicketScope,
  getTickets: () => readonly Ticket[],
  isShown: (ticket: Ticket) => boolean = () => true,
) => {
  const statuses = createQuery(() => ticketStatusesQueryOptions);
  let id = $state<string>();
  const spot = $derived.by(() => {
    const ticket = getTickets().find((it) => it.id === id);
    if (!ticket) return undefined;
    const known = statuses.data?.statuses ?? [];
    // In the order shown, for the spot to move along with the pointer
    const sorted = sortTickets(getTickets(), sortOf(getScope()), known);
    // The ones shown first, as what's bright is at the start of each part
    const inOrder = [
      ...sorted.filter(isShown),
      ...sorted.filter((it) => !isShown(it)),
    ];
    return spotAmong(inOrder, ticket, createWeighing(known));
  });

  /** Whether the keyboard told it last: a click, which moves the focus, leaves the one under the pointer. */
  let isFocused = false;
  const point = ({ type, target }: Event) => {
    if (!(target instanceof Element)) return;
    const ticket = target.closest<HTMLElement>(TICKET);
    // Still the last one between two of them
    if (ticket || !target.closest("ul")) id = ticket?.dataset.ticketId;
    isFocused = type === "focusin";
  };
  const leave = () => (id = undefined);

  return {
    /** Where it is in the progress of the tickets, if there's one. */
    get spot() {
      return spot;
    },
    /** For the element around the tickets. */
    watch: ((element) => {
      // Rather than on each ticket, as one that moves away from the pointer isn't told that it left
      const stops = [
        on(element, "pointerover", point),
        on(element, "pointerleave", leave),
        on(element, "focusin", (event) => {
          // Not once back from a window, after a click
          if (
            event.target instanceof Element &&
            event.target.matches(":focus-visible")
          )
            point(event);
        }),
        on(element, "focusout", () => isFocused && leave()),
      ];
      return () => {
        for (const stop of stops) stop();
      };
    }) satisfies Attachment<HTMLElement>,
  };
};
