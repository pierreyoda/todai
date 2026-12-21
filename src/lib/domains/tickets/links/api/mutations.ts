import { createMutation, useQueryClient } from "@tanstack/svelte-query";

import type { Day } from "#core/time";
import { refreshIntegrationsAttention } from "#domains/workspaces";
import type { MutationHooks } from "#shared/ipc/mutations.ts";
import { invalidateTicketsOf, ticketKeys } from "../../api/queries";
import type { Ticket } from "../../model/types";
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
      refreshLinksOf(queryClient, getTicket().day);
      // Returned so the mutation stays pending until the lists are refetched, with the links.
      return invalidateTicketsOf(queryClient, getTicket().day);
    },
  }));
};

/**
 * Creates a ticket at the end of `getDay()` with a link, titled after its pull request or issue if known. Must be
 * called during component initialization.
 */
export const createAddTicketFromLinkMutation = (getDay: () => Day) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ url, title }: { url: string; title?: string }) =>
      invokeLinks({
        name: "create_ticket_from_link",
        args: { day: getDay(), url, title },
      }),
    onSuccess: () => {
      refreshLinksOf(queryClient, getDay());
      // Returned so the mutation stays pending until the list is refetched, with the ticket.
      return invalidateTicketsOf(queryClient, getDay());
    },
  }));
};

/** Removes one of the links of `getTicket()`. Must be called during component initialization. */
export const createRemoveTicketLinkMutation = (getTicket: () => Ticket) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (link: TicketLink) =>
      invokeLinks({
        name: "remove_ticket_link",
        args: { id: link.id },
      }),
    // Returned so the mutation stays pending until the lists are refetched, without the link.
    onSuccess: () => invalidateTicketsOf(queryClient, getTicket().day),
  }));
};

/**
 * Fetches again the status of a link of `getTicket()`, however recently fetched. Must be called during component
 * initialization.
 *
 * Succeeds with the problem its provider couldn't be asked because of, if any: the link then keeps its last known
 * status.
 */
export const createRefreshTicketLinkMutation = (getTicket: () => Ticket) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (link: TicketLink) =>
      invokeLinks({ name: "refresh_link", args: { id: link.id } }),
    // Returned so the mutation stays pending until the lists are refetched, with the status.
    onSuccess: (outcome) => {
      refreshIntegrationsAttention(queryClient);
      if (outcome.refreshed > 0)
        return invalidateTicketsOf(queryClient, getTicket().day);
    },
  }));
};

/** Refreshes what a done rule changes: the rules, and how every ticket's Notion pages are shown. */
const afterRuleChange = (queryClient: ReturnType<typeof useQueryClient>) =>
  Promise.all([
    queryClient.invalidateQueries({ queryKey: notionDoneRuleKeys.list() }),
    queryClient.invalidateQueries({ queryKey: ticketKeys.all }),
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
