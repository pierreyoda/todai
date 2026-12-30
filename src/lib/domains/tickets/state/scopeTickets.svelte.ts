import { createQuery } from "@tanstack/svelte-query";
import { keepProblems, PROVIDERS, type Provider } from "#core/integrations";
import { type Tag, tagsQueryOptions } from "#domains/tags";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import { ticketsQueryOptions } from "../api/queries";
import { linkStatusesQueryOptions } from "../links/api/queries";
import { linkProvider } from "../links/model/links";
import type { TicketLink } from "../links/model/types";
import type { TicketScope } from "../model/types";

/**
 * The tickets of `scope`, as its pages show them (its list, its board), along with the tags and the statuses of their
 * links. Must be called during component initialization, of a page shown once the active workspace is usable (see
 * `ActiveWorkspaceGuard`).
 *
 * The statuses are asked through the workspace's connections to their providers: as shown, then regularly, unless only
 * when asked (e.g. once a link is added). Those of the links that Notion adds to its tickets are asked at once.
 */
export const createScopeTickets = (scope: TicketScope) => {
  const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
  const tags = createQuery(() => tagsQueryOptions);
  const tickets = createQuery(() => ticketsQueryOptions(scope));

  const connectedTo = (provider: Provider) =>
    isConnected(activeWorkspace.data, provider);
  const connected = $derived(PROVIDERS.some(connectedTo));
  const autoRefresh = $derived(
    connected && !!activeWorkspace.data?.linksAutoRefresh,
  );
  const linkStatuses = createQuery(() => ({
    ...linkStatusesQueryOptions(scope),
    enabled: autoRefresh,
  }));
  // Also when coming back to the app: TanStack Query only watches the page's visibility, which switching apps leaves
  $effect(() => {
    if (!autoRefresh) return;
    const refresh = () => linkStatuses.refetch({ cancelRefetch: false });
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  });

  const newLinks = $derived(
    (tickets.data ?? []).flatMap(({ links }) =>
      links.filter((link) => {
        const provider = linkProvider(link);
        return !link.fetchedAt && !!provider && connectedTo(provider);
      }),
    ),
  );
  /** Once each: a provider that can't be asked, or whose answer can't be read, isn't asked in a loop. */
  const askedLinks = new Set<TicketLink["id"]>();
  $effect(() => {
    // The refresh in progress can be the one that adds or fetches them: they're looked at again once it ends
    if (linkStatuses.isFetching) return;
    const unasked = newLinks.filter(({ id }) => !askedLinks.has(id));
    if (unasked.length === 0) return;
    for (const { id } of unasked) askedLinks.add(id);
    void linkStatuses.refetch({ cancelRefetch: false });
  });

  /** The tags, with `linkedTicketsCount` counting only the tickets of `scope` (unknown until they're loaded). */
  const scopeTags = $derived.by(() => {
    const allTags = tags.data ?? [];
    if (!tickets.data) {
      return allTags.map((tag) => ({ ...tag, linkedTicketsCount: undefined }));
    }
    const counts = new Map<Tag["id"], number>();
    for (const { tagIds } of tickets.data) {
      for (const tagId of tagIds) {
        counts.set(tagId, (counts.get(tagId) ?? 0) + 1);
      }
    }
    return allTags.map((tag) => ({
      ...tag,
      linkedTicketsCount: counts.get(tag.id) ?? 0,
    }));
  });
  /** Why providers couldn't be asked about the statuses of the tickets' links, if so. */
  const linksProblems = $derived(
    keepProblems(linkStatuses.data?.problems, connectedTo),
  );

  return {
    tickets,
    tags,
    get scopeTags() {
      return scopeTags;
    },
    get linksProblems() {
      return linksProblems;
    },
  };
};
