<script lang="ts">
import type { CreateQueryResult } from "@tanstack/svelte-query";
import { type ProviderProblems, problemEntries } from "#core/integrations";
import type { Tag } from "#domains/tags";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import { isDefined } from "#shared/utils/isDefined.ts";
import ConnectIntegrationTip from "../links/ui/ConnectIntegrationTip.svelte";
import LinkStatusesIndicator from "../links/ui/LinkStatusesIndicator.svelte";
import { isAssignedAs } from "../model/assignees";
import type { Ticket, TicketScope } from "../model/types";
import { createTicketAssigneeFilter } from "../state/ticketAssigneeFilter.svelte";
import { createTicketPeople } from "../state/ticketPeople.svelte";
import { TicketSearch } from "../state/ticketSearch.svelte";
import { createTicketSorting } from "../state/ticketSorting.svelte";
import HiddenTicketsNote from "./HiddenTicketsNote.svelte";
import TicketAssigneeFilterMenu from "./TicketAssigneeFilterMenu.svelte";
import TicketCreateSection from "./TicketCreateSection.svelte";
import TicketList from "./TicketList.svelte";
import TicketPanelFilters from "./TicketPanelFilters.svelte";
import TicketPeopleFilter from "./TicketPeopleFilter.svelte";
import TicketSortMenu from "./TicketSortMenu.svelte";
import TicketsEmptyState from "./TicketsEmptyState.svelte";
import UnfinishedTicketsBanner from "./UnfinishedTicketsBanner.svelte";

type TicketPanelProps = {
  scope: TicketScope;
  /** The tickets of `scope`, queried by the page, which also derives the tags' counts from them. */
  tickets: CreateQueryResult<Ticket[]>;
  tags: readonly Tag[];
  selectedTagId: Tag["id"] | null;
  onSelectedTagChanged: (id: Tag["id"] | null) => void;
  /** Why providers couldn't be asked about the statuses of the tickets' links, if so. */
  linksProblems?: ProviderProblems;
};
const {
  scope,
  tickets,
  tags,
  selectedTagId,
  onSelectedTagChanged,
  linksProblems,
}: TicketPanelProps = $props();

const search = new TicketSearch(
  () => tickets.data ?? [],
  () => tags,
);
const assigneeFilter = createTicketAssigneeFilter();
const sorting = createTicketSorting(() => scope);
const people = createTicketPeople(
  () => scope,
  () => tickets.data ?? [],
);
const filteredTickets = $derived(
  search.filter(
    (tickets.data ?? []).filter(
      (ticket) =>
        people.isShown(ticket) &&
        (!selectedTagId || ticket.tagIds.includes(selectedTagId)) &&
        isAssignedAs(ticket, assigneeFilter.applied),
    ),
  ),
);
const shownTickets = $derived(sorting.apply(filteredTickets));
/** Not when they're sorted otherwise, nor while a search or a filter hides some of them, among which dropped tickets could land. */
const reorderable = $derived(
  sorting.current === "manual" &&
    !search.active &&
    !people.isMineOnly &&
    !selectedTagId &&
    !assigneeFilter.applied,
);

const filterSelectedTags = $derived(
  [tags.find(({ id }) => id === selectedTagId) ?? null].filter(isDefined),
);
/** Only when the filters are what empty the list: otherwise, there are no tickets at all. */
const hasTickets = $derived((tickets.data?.length ?? 0) > 0);
const emptyFilterTag = $derived(
  hasTickets ? (filterSelectedTags[0] ?? null) : null,
);
const emptyAssignee = $derived(hasTickets ? assigneeFilter.applied : null);
const emptySearchQuery = $derived(
  hasTickets && search.active ? search.query.trim() : null,
);
</script>

<section class="container">
  <div class="toolbar">
    <SearchField
      bind:value={search.query}
      label="Search tickets"
      focusShortcut
      class="max-w-xs"
    />
    <TicketSortMenu {sorting} />
    <TicketPeopleFilter {people} />
    <TicketAssigneeFilterMenu filter={assigneeFilter} />
    <TicketPanelFilters
      selectedTags={filterSelectedTags}
      onDismissedTag={(id) => {
        if (id === selectedTagId) onSelectedTagChanged(null);
      }}
    />
    {#if problemEntries(linksProblems).length > 0}
      <LinkStatusesIndicator
        problems={linksProblems ?? {}}
        links={tickets.data?.flatMap((ticket) => ticket.links) ?? []}
      />
    {/if}
  </div>
  <TicketCreateSection {scope} />
  {#if scope.kind === "day"}
    <UnfinishedTicketsBanner day={scope.day} {tags} />
  {/if}
  {#if tickets.isPending || people.isPending}
    <p class="status">Loading…</p>
  {:else if tickets.isError || people.error}
    <p class="error" role="alert">{String(tickets.error ?? people.error)}</p>
  {:else}
    {#if filteredTickets.length > 0}
      <HiddenTicketsNote
        count={filteredTickets.length - shownTickets.length}
        {sorting}
      />
      <TicketList
        tickets={shownTickets}
        {scope}
        {tags}
        {reorderable}
      />
      <ConnectIntegrationTip tickets={tickets.data ?? []} />
    {:else}
      <!-- Keyed by the case, so switching between cases replays the entrance, but typing a search doesn't -->
      {#key `${emptySearchQuery !== null}:${emptyFilterTag?.id}:${emptyAssignee?.assignee}:${people.current}`}
        <TicketsEmptyState
          {scope}
          filterTag={emptyFilterTag}
          onClearFilter={() => onSelectedTagChanged(null)}
          filterAssignee={emptyAssignee && {
            name: emptyAssignee.assignee
              ? assigneeFilter.members.nameOf(emptyAssignee.assignee)
              : null,
          }}
          onClearAssignee={() => assigneeFilter.pick(null)}
          onShowEveryone={hasTickets && people.isMineOnly
            ? () => people.pick("everyone")
            : undefined}
          searchQuery={emptySearchQuery}
          onClearSearch={() => search.clear()}
        />
      {/key}
    {/if}
  {/if}
</section>

<style lang="postcss">
  @reference "tailwindcss";

  .container {
    /* Takes the width left by the side panel */
    @apply min-w-0 flex-1 h-full flex flex-col p-4;
  }

  .toolbar {
    @apply flex items-center gap-2 p-2;
  }

  .status {
    @apply p-2 text-sm text-slate-700;
  }
  .error {
    @apply p-2 text-sm text-red-300;
  }
</style>
