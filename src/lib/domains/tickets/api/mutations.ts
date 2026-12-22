import type { UUID } from "node:crypto";
import {
  createMutation,
  type QueryClient,
  useQueryClient,
} from "@tanstack/svelte-query";

import type { Day } from "#core/time";
import { dateToTodaiDate, formatRelativeDay } from "#core/time";
import { planningKeys, type Sprint } from "#domains/planning";
import { tagKeys } from "#domains/tags";
import type { MutationHooks } from "#shared/ipc/mutations.ts";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { reorderTickets } from "../model/order";
import { bySprint } from "../model/sprintOffers";
import type {
  Estimate,
  Placement,
  Planning,
  PlanningGroupKind,
  Ticket,
  TicketScope,
} from "../model/types";
import { invokeTickets } from "./commands";
import {
  cancelTicketLists,
  invalidateTickets,
  setCachedTicketDescription,
  ticketKeys,
} from "./queries";
import { playTicketCompletedSound } from "./sounds";

type NewTicket = { planning: Planning } & Pick<Ticket, "title"> &
  Partial<Pick<Ticket, "tagIds" | "assignee">>;
type TicketUpdate = {
  ticket: Pick<Ticket, "id">;
  changes: Partial<
    Pick<
      Ticket,
      | "title"
      | "day"
      | "sprintId"
      | "chantierId"
      | "completed"
      | "urgent"
      | "tagIds"
      | "assignee"
    >
  >;
};
type TicketTagging = {
  ticket: Pick<Ticket, "id">;
  tagIds: readonly UUID[];
};

/** Creates a ticket after all the others. Must be called during component initialization. */
export const createAddTicketMutation = (
  hooks: MutationHooks<NewTicket, Ticket> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ planning, title, tagIds, assignee }: NewTicket) =>
      invokeTickets({
        name: "create_ticket",
        args: { planning, title, tagIds, assignee: assignee ?? undefined },
      }),
    onSuccess: (created, ticket) => {
      hooks.onSuccess?.(created, ticket);
      // Returned so the mutation stays pending until the lists are refetched, with it, and the tags' linked tickets
      // counts if it has some.
      return Promise.all([
        invalidateTickets(queryClient),
        created.tagIds.length > 0
          ? queryClient.invalidateQueries({ queryKey: tagKeys.all })
          : undefined,
      ]);
    },
    onError: (error, ticket) => hooks.onError?.(error, ticket),
  }));
};

/**
 * Changes a ticket's title, completion, urgency, tags, day, sprint, chantier and/or assignee (`null` removes these four).
 * Must be called during component initialization.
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
      // Returned so the mutation stays pending until the lists are refetched, and the tags' linked tickets counts if
      // its tags changed.
      return Promise.all([
        invalidateTickets(queryClient),
        update.changes.tagIds
          ? queryClient.invalidateQueries({ queryKey: tagKeys.all })
          : undefined,
      ]);
    },
    onError: (error, update) => hooks.onError?.(error, update),
  }));
};

/** Whether `ticket` is in a sprint: not if its sprint was deleted, which it still refers to. */
const isInSprint = (queryClient: QueryClient, { sprintId }: Ticket) => {
  if (!sprintId) return false;
  const sprints = queryClient.getQueryData<Sprint[]>(planningKeys.sprints());
  return !sprints || sprints.some(({ id }) => id === sprintId);
};

/** Reopens `ticket`, just completed. Tells if it fails, as it's asked from a toast. */
const reopenTicket = async (queryClient: QueryClient, ticket: Ticket) => {
  try {
    await invokeTickets({
      name: "toggle_ticket",
      args: { id: ticket.id, completed: false },
    });
  } catch {
    toasts.show(`Could not reopen “${ticket.title}”`, { tone: "error" });
    return;
  }
  await invalidateTickets(queryClient);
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
      // Kept as it was: the undo outlives the ticket's component
      const ticket = getTicket();
      // Planned on nothing, it leaves the backlog, the only view it was in
      if (completed && !ticket.day && !isInSprint(queryClient, ticket)) {
        toasts.show(`Completed “${ticket.title}”`, {
          action: {
            label: "Undo",
            onClick: () => void reopenTicket(queryClient, ticket),
          },
        });
      }
      // Returned so the mutation stays pending until the lists are refetched.
      return invalidateTickets(queryClient);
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
    onSuccess: () => invalidateTickets(queryClient),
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
    onSuccess: () => invalidateTickets(queryClient),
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
    // The ticket as it was when saving started, even if its component shows another one meanwhile
    onMutate: async (description) => {
      const ticket = getTicket();
      if (optimistic) {
        // So that a refetch in flight doesn't show the former description back
        await cancelTicketLists(queryClient);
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
      return invalidateTickets(queryClient);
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
        invalidateTickets(queryClient),
        queryClient.invalidateQueries({ queryKey: tagKeys.all }),
      ]);
    },
    onError: (error, tagging) => hooks.onError?.(error, tagging),
  }));
};

/** Moves `ticket` to `day`, or removes its day if `null`. */
const moveTicket = async (
  queryClient: QueryClient,
  ticket: Ticket,
  day: Day | null,
) => {
  await invokeTickets({
    name: "update_ticket",
    args: { params: { id: ticket.id, day } },
  });
  await invalidateTickets(queryClient);
};

/**
 * Moves `getTicket()` to another day, or removes its day if `null`: it keeps the rest of its planning, and its place in
 * the order of the workspace. Must be called during component initialization.
 *
 * @param undoable Whether to tell where it went, offering to move it back: for a ticket leaving the list it's moved
 * from.
 */
export const createMoveTicketMutation = (
  getTicket: () => Ticket,
  { undoable = false } = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    // Returned so the mutation stays pending until the lists are refetched, without the ticket.
    mutationFn: (day: Day | null) => moveTicket(queryClient, getTicket(), day),
    onSuccess: (_, day) => {
      if (!undoable) return;
      // Kept as it was: the undo outlives the ticket's component
      const ticket = getTicket();
      const today = dateToTodaiDate(new Date());
      toasts.show(
        day
          ? `Moved “${ticket.title}” to ${formatRelativeDay(day, today)}`
          : `Removed the day of “${ticket.title}”`,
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

/** Moves tickets to `getDay()`, at once: they keep their order. Must be called during component initialization. */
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
    onSuccess: () => invalidateTickets(queryClient),
  }));
};

/** A sprint, or a chantier. */
type Group = { id: UUID; name: string };

/** Plans `ticket` in the sprint, or the chantier, `id`: in none if `null`. */
const planTicket = async (
  queryClient: QueryClient,
  ticket: Ticket,
  kind: PlanningGroupKind,
  id: UUID | null,
) => {
  await invokeTickets({
    name: "update_ticket",
    args: {
      params: {
        id: ticket.id,
        ...(kind === "sprint" ? { sprintId: id } : { chantierId: id }),
      },
    },
  });
  await invalidateTickets(queryClient);
};

/**
 * Plans `getTicket()` in another sprint, or another chantier, or in none if `null`: it keeps the rest of its planning.
 * Tells where it went, offering to put it back, as it may leave the list it's planned from: `getFormer` tells the one
 * it's in, if it still exists. Must be called during component initialization.
 */
export const createPlanTicketMutation = (
  getTicket: () => Ticket,
  kind: PlanningGroupKind,
  getFormer: () => Group | undefined,
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (group: Group | null) =>
      planTicket(queryClient, getTicket(), kind, group?.id ?? null),
    // Kept as they were: the undo outlives the ticket's component
    onMutate: () => ({ ticket: getTicket(), former: getFormer() }),
    onSuccess: (_, group, { ticket, former }) => {
      toasts.show(
        group
          ? `Moved “${ticket.title}” to ${group.name}`
          : `Removed the ${kind} of “${ticket.title}”`,
        {
          action: {
            label: "Undo",
            onClick: () =>
              void planTicket(
                queryClient,
                ticket,
                kind,
                former?.id ?? null,
              ).catch(() =>
                toasts.show(`Could not move “${ticket.title}” back`, {
                  tone: "error",
                }),
              ),
          },
        },
      );
    },
    onError: () =>
      toasts.show(`Could not move “${getTicket().title}”`, { tone: "error" }),
  }));
};

/** Moves tickets to a sprint at once, or out of theirs if `null`. */
const moveToSprint = async (
  queryClient: QueryClient,
  tickets: readonly Ticket[],
  sprintId: UUID | null,
) => {
  await invokeTickets({
    name: "move_tickets_to_sprint",
    args: { ids: tickets.map(({ id }) => id), sprintId },
  });
  await invalidateTickets(queryClient);
};

/**
 * Moves tickets of the sprint `getFrom()` to another one, or out of it if `null`, at once, offering to put them back.
 * Must be called during component initialization.
 */
export const createMoveTicketsToSprintMutation = (getFrom: () => Group) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({
      tickets,
      to,
    }: {
      tickets: readonly Ticket[];
      to: Group | null;
    }) => moveToSprint(queryClient, tickets, to?.id ?? null),
    // Kept as it was: the undo outlives the component
    onMutate: () => ({ from: getFrom() }),
    onSuccess: (_, { tickets, to }, { from }) => {
      const what =
        tickets.length === 1 ? "1 ticket" : `${tickets.length} tickets`;
      toasts.show(
        to
          ? `Moved ${what} to ${to.name}`
          : `Moved ${what} out of ${from.name}`,
        {
          action: {
            label: "Undo",
            onClick: () =>
              void moveToSprint(queryClient, tickets, from.id).catch(() =>
                toasts.show(`Could not move them back to ${from.name}`, {
                  tone: "error",
                }),
              ),
          },
        },
      );
    },
  }));
};

/** Doesn't offer `tickets` for the sprint `sprintId` anymore. */
const refuseOffer = (tickets: readonly Ticket[], sprintId: UUID) =>
  tickets.length > 0
    ? invokeTickets({
        name: "refuse_sprint_offer",
        args: { ids: tickets.map(({ id }) => id), sprintId },
      })
    : undefined;

/**
 * Moves to the sprint `getSprint()` some of the tickets that are in it in Notion, offering to put each one back, and
 * doesn't offer those `refused` anymore. Must be called during component initialization.
 */
export const createAcceptSprintOfferMutation = (getSprint: () => Group) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async ({
      moved,
      refused,
    }: {
      moved: readonly Ticket[];
      refused: readonly Ticket[];
    }) => {
      const { id } = getSprint();
      await refuseOffer(refused, id);
      if (moved.length > 0) await moveToSprint(queryClient, moved, id);
      else await invalidateTickets(queryClient);
    },
    // Kept as they were: the undo outlives the component
    onMutate: ({ moved }) => {
      const sprints = queryClient.getQueryData<Sprint[]>(
        planningKeys.sprints(),
      );
      return { sprint: getSprint(), former: bySprint(moved, sprints ?? []) };
    },
    onSuccess: (_, { moved }, { sprint, former }) => {
      if (moved.length === 0) return;
      const what = moved.length === 1 ? "1 ticket" : `${moved.length} tickets`;
      toasts.show(`Moved ${what} to ${sprint.name}`, {
        action: {
          label: "Undo",
          onClick: () =>
            void Promise.all(
              former.map(({ sprintId, tickets }) =>
                moveToSprint(queryClient, tickets, sprintId),
              ),
            ).catch(() =>
              toasts.show("Could not move them back", { tone: "error" }),
            ),
        },
      });
    },
  }));
};

/** Adds tickets to a chantier at once, or takes them out of theirs if `null`. */
const moveToChantier = async (
  queryClient: QueryClient,
  tickets: readonly Ticket[],
  chantierId: UUID | null,
) => {
  if (tickets.length > 0)
    await invokeTickets({
      name: "move_tickets_to_chantier",
      args: { ids: tickets.map(({ id }) => id), chantierId },
    });
  await invalidateTickets(queryClient);
};

/**
 * Adds to the chantier `getChantier()` some of the tickets offered for it, offering to take them out again, and doesn't
 * offer those `refused` anymore. Must be called during component initialization.
 */
export const createAddMatchingTicketsMutation = (getChantier: () => Group) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async ({
      added,
      refused,
    }: {
      added: readonly Ticket[];
      refused: readonly Ticket[];
    }) => {
      const { id: chantierId } = getChantier();
      if (refused.length > 0)
        await invokeTickets({
          name: "refuse_matching_tickets",
          args: { ids: refused.map(({ id }) => id), chantierId },
        });
      await moveToChantier(queryClient, added, chantierId);
    },
    // Kept as it was: the undo outlives the component
    onMutate: () => ({ chantier: getChantier() }),
    onSuccess: (_, { added }, { chantier }) => {
      if (added.length === 0) return;
      const what = added.length === 1 ? "1 ticket" : `${added.length} tickets`;
      toasts.show(`Added ${what} to ${chantier.name}`, {
        action: {
          label: "Undo",
          onClick: () =>
            void moveToChantier(queryClient, added, null).catch(() =>
              toasts.show(`Could not take them out of ${chantier.name}`, {
                tone: "error",
              }),
            ),
        },
      });
    },
  }));
};

/**
 * Moves `ticket` right before or after the ticket `targetId`: shown so right away in the list of `getScope()`, then put
 * back if that fails. Must be called during component initialization.
 */
export const createReorderTicketMutation = (getScope: () => TicketScope) => {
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
      const queryKey = ticketKeys.scope(getScope());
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
        queryClient.setQueryData(ticketKeys.scope(getScope()), result.previous);
      toasts.show(`Could not move “${ticket.title}”`, { tone: "error" });
    },
    // Returned so the mutation stays pending until the lists, and the calendar's, are refetched in the new order.
    onSettled: () => invalidateTickets(queryClient),
  }));
};

/** Refreshes what depends on the tickets and on whether they're deleted: tags count their linked tickets. */
const invalidateDeletion = (queryClient: QueryClient) =>
  Promise.all([
    invalidateTickets(queryClient),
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
  await invalidateDeletion(queryClient);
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
      return invalidateDeletion(queryClient);
    },
  }));
};
