import { createMutation, useQueryClient } from "@tanstack/svelte-query";

import type { Day } from "#core/time";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { invokeTickets } from "../../api/commands";
import { invalidateTicketsOf, ticketKeys } from "../../api/queries";
import { playTicketCompletedSound } from "../../api/sounds";
import type { Ticket } from "../../model/types";
import { applyMove, type BoardMove } from "../model/board";

type TicketBoardMove = { ticket: Ticket; move: BoardMove };

/**
 * Moves `ticket`, of `getDay()`, on the board (see `planDrop`): to another column, then next to another ticket, at
 * once. Shown so right away, then put back if that fails. Must be called during component initialization.
 */
export const createMoveOnBoardMutation = (getDay: () => Day) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async ({
      ticket,
      move: { changes, next },
    }: TicketBoardMove) => {
      if (changes) {
        await invokeTickets({
          name: "update_ticket",
          args: { params: { id: ticket.id, ...changes } },
        });
      }
      if (next) {
        await invokeTickets({
          name: "reorder_ticket",
          args: { id: ticket.id, ...next },
        });
      }
    },
    onMutate: async ({ ticket, move }) => {
      // Right away, as the list's checkbox does
      if (move.changes?.completed && !ticket.completed)
        playTicketCompletedSound();
      const queryKey = ticketKeys.day(getDay());
      // So that a refetch in flight doesn't show it back where it was
      await queryClient.cancelQueries({ queryKey });
      const previous = queryClient.getQueryData<Ticket[]>(queryKey);
      if (previous) {
        queryClient.setQueryData(
          queryKey,
          applyMove(previous, ticket.id, move, new Date()),
        );
      }
      return { previous };
    },
    onError: (_, { ticket }, result) => {
      if (result?.previous)
        queryClient.setQueryData(ticketKeys.day(getDay()), result.previous);
      toasts.show(`Could not move “${ticket.title}”`, { tone: "error" });
    },
    // Returned so the mutation stays pending until the lists, and the calendar's, are refetched as stored: e.g. moved to
    // another column even though it couldn't be reordered.
    onSettled: () => invalidateTicketsOf(queryClient, getDay()),
  }));
};
