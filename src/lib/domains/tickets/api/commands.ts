import type { UUID } from "node:crypto";

import type { Day } from "#core/time";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type { Estimate, Placement, Ticket, TicketMonth } from "../model/types";

type TicketCommands = {
  list_tickets: {
    args: {
      day: Day;
    };
    returns: Ticket[];
  };
  /** Tickets from `start` to `end` (inclusive), by day then in display order. */
  list_tickets_between: {
    args: {
      start: Day;
      end: Day;
    };
    returns: Ticket[];
  };
  /** Months having tickets, most recent first. */
  list_ticket_months: {
    args?: never;
    returns: TicketMonth[];
  };
  /** Creates nothing if one of `tagIds` isn't a non-deleted tag. */
  create_ticket: {
    args: {
      day: Day;
      title: string;
      description?: string;
      estimate?: Estimate;
      tagIds?: readonly UUID[];
    };
    returns: Ticket;
  };
  toggle_ticket: {
    args: {
      id: UUID;
      completed: boolean;
    };
    returns: never;
  };
  delete_ticket: {
    args: {
      id: UUID;
    };
    returns: never;
  };
  /**
   * Restores a deleted ticket to its day, at its former position, along with `tagIds`: some of its deleted tags, which
   * then come back on their other tickets too.
   *
   * Fails without restoring anything if the ticket isn't deleted, or if any of `tagIds` isn't one of its deleted tags.
   */
  restore_ticket: {
    args: {
      id: UUID;
      tagIds: readonly UUID[];
    };
    returns: never;
  };
  /**
   * Fields left out are unchanged; moving a ticket to another day puts it at the end of that day. `started` starts it,
   * keeping when it was first started if it already is, or clears when it was started. `tagIds` replaces its tags, as
   * `set_ticket_tags`: changes nothing if one of them isn't a non-deleted tag.
   */
  update_ticket: {
    args: {
      params: {
        id: UUID;
        title?: string;
        day?: Day;
        completed?: boolean;
        urgent?: boolean;
        started?: boolean;
        tagIds?: readonly UUID[];
      };
    };
    returns: never;
  };
  /**
   * Moves tickets to the end of `day`, in this order, as `update_ticket` would one by one: those already on `day` stay
   * in place. Fails without moving any if one of them is deleted or unknown.
   */
  move_tickets: {
    args: {
      ids: readonly UUID[];
      day: Day;
    };
    returns: never;
  };
  /**
   * Moves a ticket right before or after `targetId`, a ticket of the same day, among all the tickets of that day: e.g. dropped
   * there in a list showing only some of them. Moving it next to itself changes nothing.
   *
   * Fails if either is deleted or unknown, or if they're not on the same day.
   */
  reorder_ticket: {
    args: {
      id: UUID;
      targetId: UUID;
      placement: Placement;
    };
    returns: never;
  };
  /** Replaces the ticket's estimate, whatever its unit, or removes it if `null`. */
  set_ticket_estimate: {
    args: {
      id: UUID;
      estimate: Estimate | null;
    };
    returns: never;
  };
  /**
   * Sets the ticket's description, in Markdown, as typed (not trimmed), or removes it if blank. Returns it as stored:
   * `null` once removed.
   */
  set_ticket_description: {
    args: {
      id: UUID;
      description: string;
    };
    returns: string | null;
  };
  /** Replaces the ticket's tags with `tagIds`. */
  set_ticket_tags: {
    args: {
      ticketId: UUID;
      tagIds: readonly UUID[];
    };
    returns: never;
  };
};

export const invokeTickets = createInvoker<TicketCommands>("command");
