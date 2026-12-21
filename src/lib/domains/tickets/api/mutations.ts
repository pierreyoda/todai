import type { UUID } from "node:crypto";
import {
  createMutation,
  type QueryClient,
  useQueryClient,
} from "@tanstack/svelte-query";

import type { Day } from "#core/time";
import { dateToTodaiDate, formatRelativeDay } from "#core/time";
import { tagKeys } from "#domains/tags";
import type { MutationHooks } from "#shared/ipc/mutations.ts";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { reorderTickets } from "../model/order";
import type { Estimate, Placement, Ticket } from "../model/types";
import { invokeTickets } from "./commands";
import {
  cancelTicketListsOf,
  invalidateTicketsOf,
  setCachedTicketDescription,
  ticketKeys,
} from "./queries";
import { playTicketCompletedSound } from "./sounds";

type NewTicket = Pick<Ticket, "day" | "title"> &
  Partial<Pick<Ticket, "tagIds">>;
type TicketUpdate = {
  ticket: Pick<Ticket, "id" | "day">;
  changes: Partial<
    Pick<Ticket, "title" | "day" | "completed" | "urgent" | "tagIds">
  >;
};
type TicketTagging = {
  ticket: Pick<Ticket, "id" | "day">;
  tagIds: readonly UUID[];
};

/** Creates a ticket at the end of its day. Must be called during component initialization. */
export const createAddTicketMutation = (
  hooks: MutationHooks<NewTicket, Ticket> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ day, title, tagIds }: NewTicket) =>
      invokeTickets({ name: "create_ticket", args: { day, title, tagIds } }),
    onSuccess: (created, ticket) => {
      hooks.onSuccess?.(created, ticket);
      // Returned so the mutation stays pending until its day's list is refetched, with it, and the tags' linked tickets
      // counts if it has some.
      return Promise.all([
        invalidateTicketsOf(queryClient, created.day),
        created.tagIds.length > 0
          ? queryClient.invalidateQueries({ queryKey: tagKeys.all })
          : undefined,
      ]);
    },
    onError: (error, ticket) => hooks.onError?.(error, ticket),
  }));
};

/**
 * Changes a ticket's title, completion, urgency, tags and/or day: moved to another day, it goes at its end. Must be called
 * during component initialization.
 */
export const createUpdateTicketMutation = (
  hooks: MutationHooks<TicketUpdate> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ ticket, changes }: TicketUpdate) =>
      invokeTickets({
        name: "update_ticket",
        args: { params: { id: ticket.id, ...changes } },
      }),
    onSuccess: (_, update) => {
      hooks.onSuccess?.(undefined, update);
      // A ticket moved to another day leaves its former one. Returned so the mutation stays pending until the lists are
      // refetched, and the tags' linked tickets counts if its tags changed.
      const days = new Set([
        update.ticket.day,
        update.changes.day ?? update.ticket.day,
      ]);
      return Promise.all([
        ...[...days].map((day) => invalidateTicketsOf(queryClient, day)),
        update.changes.tagIds
          ? queryClient.invalidateQueries({ queryKey: tagKeys.all })
          : undefined,
      ]);
    },
    onError: (error, update) => hooks.onError?.(error, update),
  }));
};

/**
 * Sets whether `getTicket()` is completed. Must be called during component initialization.
 *
 * @param hooks Its `onError` lets the caller revert its optimistic state.
 */
export const createToggleTicketMutation = (
  getTicket: () => Ticket,
  hooks: MutationHooks<boolean> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (completed: boolean) =>
      invokeTickets({
        name: "toggle_ticket",
        args: { id: getTicket().id, completed },
      }),
    // Right away, like the optimistic check, rather than once the lists are refetched
    onMutate: (completed) => {
      if (completed) playTicketCompletedSound();
    },
    onSuccess: (_, completed) => {
      hooks.onSuccess?.(undefined, completed);
      // Returned so the mutation stays pending until the lists are refetched.
      return invalidateTicketsOf(queryClient, getTicket().day);
    },
    onError: (error, completed) => hooks.onError?.(error, completed),
  }));
};

/**
 * Sets the estimate of `getTicket()`, replacing any previous one whatever its unit, or removes it if `null`.
 * Must be called during component initialization.
 */
export const createSetTicketEstimateMutation = (getTicket: () => Ticket) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (estimate: Estimate | null) =>
      invokeTickets({
        name: "set_ticket_estimate",
        args: { id: getTicket().id, estimate },
      }),
    // Returned so the mutation stays pending until the lists (and the months' estimate totals) are refetched.
    onSuccess: () => invalidateTicketsOf(queryClient, getTicket().day),
  }));
};

/** Marks `getTicket()` as urgent, or not. Must be called during component initialization. */
export const createSetTicketUrgentMutation = (getTicket: () => Ticket) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (urgent: boolean) =>
      invokeTickets({
        name: "update_ticket",
        args: { params: { id: getTicket().id, urgent } },
      }),
    // Returned so the mutation stays pending until the lists are refetched.
    onSuccess: () => invalidateTicketsOf(queryClient, getTicket().day),
    onError: (_, urgent) => {
      const { title } = getTicket();
      toasts.show(
        `Could not mark “${title}” as ${urgent ? "urgent" : "not urgent"}`,
        { tone: "error" },
      );
    },
  }));
};

/**
 * Sets the description of `getTicket()`, in Markdown, as typed, or removes it if blank. Must be called during component
 * initialization.
 *
 * The saved description replaces the cached one in the lists, rather than refetching them at each autosave.
 *
 * @param optimistic Whether to show the description in the lists right away, then tell if saving it fails and show the
 * saved one back: e.g. for a task checked from the lists. The editor rather tells about failures itself, and keeps the
 * text that couldn't be saved.
 */
export const createSetTicketDescriptionMutation = (
  getTicket: () => Ticket,
  { optimistic = false } = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (description: string) =>
      invokeTickets({
        name: "set_ticket_description",
        args: { id: getTicket().id, description },
      }),
    // The ticket as it was when saving started: the lists to update are its day's, even if it's moved meanwhile
    onMutate: async (description) => {
      const ticket = getTicket();
      if (optimistic) {
        // So that a refetch in flight doesn't show the former description back
        await cancelTicketListsOf(queryClient, ticket);
        // As the backend stores it: a blank description is none
        setCachedTicketDescription(
          queryClient,
          ticket,
          description.trim() === "" ? undefined : description,
        );
      }
      return { ticket };
    },
    onSuccess: (saved, _, result) => {
      // Already shown when optimistic: not replaced, as the cache may already show a later change that's being saved
      if (!optimistic)
        setCachedTicketDescription(
          queryClient,
          result.ticket,
          saved ?? undefined,
        );
    },
    onError: (_, __, result) => {
      if (!optimistic) return;
      const ticket = result?.ticket ?? getTicket();
      toasts.show(`Could not save the description of “${ticket.title}”`, {
        tone: "error",
      });
      // Returned so the mutation stays pending until the lists are refetched, with the saved description: rather than
      // the one shown before, as other changes may have been saved since.
      return invalidateTicketsOf(queryClient, ticket.day);
    },
  }));
};

/** Replaces a ticket's tags with `tagIds`. Must be called during component initialization. */
export const createSetTicketTagsMutation = (
  hooks: MutationHooks<TicketTagging> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ ticket, tagIds }: TicketTagging) =>
      invokeTickets({
        name: "set_ticket_tags",
        args: { ticketId: ticket.id, tagIds },
      }),
    onSuccess: (_, tagging) => {
      hooks.onSuccess?.(undefined, tagging);
      // The ticket's tags, and the tags' linked tickets counts. Returned so the mutation stays pending until they're
      // refetched.
      return Promise.all([
        invalidateTicketsOf(queryClient, tagging.ticket.day),
        queryClient.invalidateQueries({ queryKey: tagKeys.all }),
      ]);
    },
    onError: (error, tagging) => hooks.onError?.(error, tagging),
  }));
};

/** Moves `ticket` to the end of `day`, then refreshes both its days. */
const moveTicket = async (
  queryClient: QueryClient,
  ticket: Ticket,
  day: Day,
) => {
  await invokeTickets({
    name: "update_ticket",
    args: { params: { id: ticket.id, day } },
  });
  await Promise.all(
    [ticket.day, day].map((day) => invalidateTicketsOf(queryClient, day)),
  );
};

/**
 * Moves `getTicket()` to the end of another day. Must be called during component initialization.
 *
 * @param undoable Whether to tell where it went, offering to move it back (at the end of its former day): for a ticket
 * leaving the list it's moved from.
 */
export const createMoveTicketMutation = (
  getTicket: () => Ticket,
  { undoable = false } = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    // Returned so the mutation stays pending until the lists are refetched: the ticket leaves its former day for `day`.
    mutationFn: (day: Day) => moveTicket(queryClient, getTicket(), day),
    onSuccess: (_, day) => {
      if (!undoable) return;
      // Kept as it was: the undo outlives the ticket's component
      const ticket = getTicket();
      const today = dateToTodaiDate(new Date());
      toasts.show(
        `Moved “${ticket.title}” to ${formatRelativeDay(day, today)}`,
        {
          action: {
            label: "Undo",
            onClick: () =>
              void moveTicket(
                queryClient,
                { ...ticket, day },
                ticket.day,
              ).catch(() =>
                toasts.show(`Could not move “${ticket.title}” back`, {
                  tone: "error",
                }),
              ),
          },
        },
      );
    },
  }));
};

/** Moves tickets to the end of `getDay()`, in this order, at once. Must be called during component initialization. */
export const createMoveTicketsMutation = (getDay: () => Day) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (tickets: readonly Ticket[]) =>
      invokeTickets({
        name: "move_tickets",
        args: { ids: tickets.map(({ id }) => id), day: getDay() },
      }),
    // Returned so the mutation stays pending until the lists are refetched: the tickets leave their days for
    // `getDay()`.
    onSuccess: (_, tickets) => {
      const days = new Set([getDay(), ...tickets.map(({ day }) => day)]);
      return Promise.all(
        [...days].map((day) => invalidateTicketsOf(queryClient, day)),
      );
    },
  }));
};

/**
 * Moves `ticket`, of `getDay()`, right before or after the ticket `targetId`: shown so right away, then put back if
 * that fails. Must be called during component initialization.
 */
export const createReorderTicketMutation = (getDay: () => Day) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({
      ticket,
      targetId,
      placement,
    }: {
      ticket: Ticket;
      targetId: Ticket["id"];
      placement: Placement;
    }) =>
      invokeTickets({
        name: "reorder_ticket",
        args: { id: ticket.id, targetId, placement },
      }),
    onMutate: async ({ ticket, targetId, placement }) => {
      const queryKey = ticketKeys.day(getDay());
      // So that a refetch in flight doesn't show the former order back
      await queryClient.cancelQueries({ queryKey });
      const previous = queryClient.getQueryData<Ticket[]>(queryKey);
      if (previous) {
        queryClient.setQueryData(
          queryKey,
          reorderTickets(previous, ticket.id, targetId, placement),
        );
      }
      return { previous };
    },
    onError: (_, { ticket }, result) => {
      if (result?.previous)
        queryClient.setQueryData(ticketKeys.day(getDay()), result.previous);
      toasts.show(`Could not move “${ticket.title}”`, { tone: "error" });
    },
    // Returned so the mutation stays pending until the lists, and the calendar's, are refetched in the new order.
    onSettled: () => invalidateTicketsOf(queryClient, getDay()),
  }));
};

/** Refreshes what depends on the tickets of `day` and on whether they're deleted: tags count their linked tickets. */
const invalidateDeletionOf = (queryClient: QueryClient, day: Day) =>
  Promise.all([
    invalidateTicketsOf(queryClient, day),
    queryClient.invalidateQueries({ queryKey: tagKeys.all }),
  ]);

/**
 * Restores `ticket`, just deleted, at its place: its tags weren't deleted along with it. Tells if it fails, as it's
 * asked from a toast, once the ticket's component is gone.
 */
const undoDeletion = async (queryClient: QueryClient, ticket: Ticket) => {
  try {
    await invokeTickets({
      name: "restore_ticket",
      args: { id: ticket.id, tagIds: [] },
    });
  } catch {
    toasts.show(`Could not restore “${ticket.title}”`, { tone: "error" });
    return;
  }
  await invalidateDeletionOf(queryClient, ticket.day);
};

/** Deletes `getTicket()`, offering to undo it. Must be called during component initialization. */
export const createDeleteTicketMutation = (getTicket: () => Ticket) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () =>
      invokeTickets({
        name: "delete_ticket",
        args: { id: getTicket().id },
      }),
    onSuccess: () => {
      // Kept as it is now: the undo outlives the ticket's component
      const ticket = getTicket();
      toasts.show(`Deleted “${ticket.title}”`, {
        action: {
          label: "Undo",
          onClick: () => void undoDeletion(queryClient, ticket),
        },
      });
      // Returned so the mutation stays pending until the lists are refetched.
      return invalidateDeletionOf(queryClient, ticket.day);
    },
  }));
};
