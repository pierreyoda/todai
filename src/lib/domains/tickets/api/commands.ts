import type { UUID } from "node:crypto";

import type { Day } from "#core/time";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type {
  DayTicket,
  Estimate,
  Placement,
  Planning,
  SprintOffer,
  Ticket,
  TicketMonth,
  TicketScope,
} from "../model/types";

type TicketCommands = {
  /** In the order of the workspace. */
  list_tickets: {
    args: {
      scope: TicketScope;
    };
    returns: Ticket[];
  };
  /** The non-deleted tickets among `ids`, wherever they're planned, in the order of the workspace. */
  list_tickets_by_ids: {
    args: {
      ids: readonly string[];
    };
    returns: Ticket[];
  };
  /** Tickets from `start` to `end` (inclusive), by day then in display order. */
  list_tickets_between: {
    args: {
      start: Day;
      end: Day;
    };
    returns: DayTicket[];
  };
  /** Months having tickets, most recent first. */
  list_ticket_months: {
    args?: never;
    returns: TicketMonth[];
  };
  /** Creates it after all the others. Creates nothing if one of `tagIds` isn't a non-deleted tag. */
  create_ticket: {
    args: {
      planning: Planning;
      title: string;
      description?: string;
      estimate?: Estimate;
      tagIds?: readonly UUID[];
      /** A member of the team. */
      assignee?: string;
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
   * Restores a deleted ticket where it was planned, at its former position, along with `tagIds`: some of its deleted
   * tags, which then come back on their other tickets too.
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
   * Fields left out are unchanged, and `null` clears `day`, `sprintId`, `chantierId` and `assignee`: wherever it's
   * planned, a ticket keeps its place in the order of the workspace. `started` starts it,
   * keeping when it was first started if it already is, or clears when it was started. `tagIds` replaces its tags, as
   * `set_ticket_tags`: changes nothing if one of them isn't a non-deleted tag.
   */
  update_ticket: {
    args: {
      params: {
        id: UUID;
        title?: string;
        day?: Day | null;
        sprintId?: UUID | null;
        chantierId?: UUID | null;
        assignee?: string | null;
        completed?: boolean;
        urgent?: boolean;
        started?: boolean;
        tagIds?: readonly UUID[];
      };
    };
    returns: never;
  };
  /**
   * Moves tickets to `day`, as `update_ticket` would one by one: they keep their order. Fails without moving any if
   * one of them is deleted or unknown.
   */
  move_tickets: {
    args: {
      ids: readonly UUID[];
      day: Day;
    };
    returns: never;
  };
  /**
   * Moves tickets to a sprint, or out of theirs if `null`: they keep their day, their chantier and their order. Fails
   * without moving any if one of them, or the sprint, is deleted or unknown.
   */
  move_tickets_to_sprint: {
    args: {
      ids: readonly UUID[];
      sprintId: UUID | null;
    };
    returns: never;
  };
  /** Adds tickets to a chantier, or takes them out of theirs if `null`, as `move_tickets_to_sprint`. */
  move_tickets_to_chantier: {
    args: {
      ids: readonly UUID[];
      chantierId: UUID | null;
    };
    returns: never;
  };
  /** The tickets without a chantier that are of this one in Notion, but those refused for it. */
  list_matching_tickets: {
    args: {
      chantierId: UUID;
    };
    returns: Ticket[];
  };
  /** Doesn't list these tickets for this chantier anymore. */
  refuse_matching_tickets: {
    args: {
      ids: readonly UUID[];
      chantierId: UUID;
    };
    returns: never;
  };
  /**
   * The incomplete tickets of the user that are in another sprint in Notion, by the sprint to move them to, the soonest
   * first: but those refused for it.
   */
  list_sprint_offers: {
    args?: never;
    returns: SprintOffer[];
  };
  /** The IDs of those of this sprint that are the user's: the regular ones, and the synced ones they have in Notion. */
  list_my_tickets: { args: { sprintId: UUID }; returns: UUID[] };
  /** The tickets that the user is to move or to complete, as this sprint ended: see `leftCount`. */
  list_left_tickets: {
    args: {
      sprintId: UUID;
    };
    returns: Ticket[];
  };
  /** Doesn't list these tickets for this sprint anymore. */
  refuse_sprint_offer: {
    args: {
      ids: readonly UUID[];
      sprintId: UUID;
    };
    returns: never;
  };
  /**
   * Moves a ticket right before or after the ticket `targetId`, among all the tickets of the workspace: so in every
   * view showing both. Moving it next to itself changes nothing. Fails if either is deleted or unknown.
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
