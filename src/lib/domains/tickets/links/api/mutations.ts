import { createMutation, useQueryClient } from "@tanstack/svelte-query";

import { refreshIntegrationsAttention } from "#domains/workspaces";
import type { MutationHooks } from "#shared/ipc/mutations.ts";
import { invalidateTickets } from "../../api/queries";
import { planningOf, scopeOf } from "../../model/scopes";
import type { Ticket, TicketScope } from "../../model/types";
import type { NotionDoneRule, TicketLink } from "../model/types";
import { invokeLinks, invokeNotionRules } from "./commands";
import { linkStatusKeys, notionDoneRuleKeys, refreshLinksOf } from "./queries";

/**
 * Adds links to `getTicket()`, in this order, from URLs as typed or pasted: normalized by the backend. Must be called
 * during component initialization.
 */
export const createAddTicketLinksMutation = (getTicket: () => Ticket) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (urls: readonly string[]) =>
      invokeLinks({
        name: "add_ticket_links",
        args: { ticketId: getTicket().id, urls },
      }),
    onSuccess: () => {
      // Their status, if they have one, even if not refreshed on their own; without waiting for their provider
      refreshLinksOf(queryClient, scopeOf(getTicket()));
      // Returned so the mutation stays pending until the lists are refetched, with the links.
      return invalidateTickets(queryClient);
    },
  }));
};

/**
 * Creates a ticket in the view of `getScope()` with a link, titled after its pull request or issue if known. Must be
 * called during component initialization.
 */
export const createAddTicketFromLinkMutation = (
  getScope: () => TicketScope,
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ url, title }: { url: string; title?: string }) =>
      invokeLinks({
        name: "create_ticket_from_link",
        args: { planning: planningOf(getScope()), url, title },
      }),
    onSuccess: () => {
      refreshLinksOf(queryClient, getScope());
      // Returned so the mutation stays pending until the list is refetched, with the ticket.
      return invalidateTickets(queryClient);
    },
  }));
};

/** Removes a link of a ticket. Must be called during component initialization. */
export const createRemoveTicketLinkMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (link: TicketLink) =>
      invokeLinks({
        name: "remove_ticket_link",
        args: { id: link.id },
      }),
    // Returned so the mutation stays pending until the lists are refetched, without the link.
    onSuccess: () => invalidateTickets(queryClient),
  }));
};

/**
 * Fetches again the status of a link, however recently fetched. Must be called during component
 * initialization.
 *
 * Succeeds with the problem its provider couldn't be asked because of, if any: the link then keeps its last known
 * status.
 */
export const createRefreshTicketLinkMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (link: TicketLink) =>
      invokeLinks({ name: "refresh_link", args: { id: link.id } }),
    // Returned so the mutation stays pending until the lists are refetched, with the status.
    onSuccess: (outcome) => {
      refreshIntegrationsAttention(queryClient);
      if (outcome.refreshed > 0) return invalidateTickets(queryClient);
    },
  }));
};

/** Refreshes what a done rule changes: the rules, and how every ticket's Notion pages are shown. */
const afterRuleChange = (queryClient: ReturnType<typeof useQueryClient>) =>
  Promise.all([
    queryClient.invalidateQueries({ queryKey: notionDoneRuleKeys.list() }),
    invalidateTickets(queryClient),
    queryClient.invalidateQueries({ queryKey: linkStatusKeys.all }),
  ]);

/**
 * Sets the done rule of a Notion database, instead of any other one: every ticket linked to one of its pages then shows
 * it as the rule tells. Must be called during component initialization.
 */
export const createSetNotionDoneRuleMutation = (
  hooks: MutationHooks<NotionDoneRule, NotionDoneRule> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (rule: NotionDoneRule) =>
      invokeNotionRules({ name: "set_notion_done_rule", args: { rule } }),
    onSuccess: (saved, rule) => {
      hooks.onSuccess?.(saved, rule);
      return afterRuleChange(queryClient);
    },
    onError: (error, rule) => hooks.onError?.(error, rule),
  }));
};

/**
 * Deletes the done rule of a Notion database, by its data source's ID: its pages are then done once their Status is in
 * its Complete group again. Must be called during component initialization.
 */
export const createDeleteNotionDoneRuleMutation = (
  hooks: MutationHooks<string, boolean> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (dataSourceId: string) =>
      invokeNotionRules({
        name: "delete_notion_done_rule",
        args: { dataSourceId },
      }),
    onSuccess: (deleted, dataSourceId) => {
      hooks.onSuccess?.(deleted, dataSourceId);
      return afterRuleChange(queryClient);
    },
    onError: (error, dataSourceId) => hooks.onError?.(error, dataSourceId),
  }));
};
