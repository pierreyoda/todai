<script lang="ts">
import type { CreateQueryResult } from "@tanstack/svelte-query";
import { type ProviderProblems, problemEntries } from "#core/integrations";
import type { Tag } from "#domains/tags";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import FilterBar from "#shared/ui/organisms/FilterBar.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Page from "#shared/ui/wrappers/Page.svelte";
import { isDefined } from "#shared/utils/isDefined.ts";
import ConnectIntegrationTip from "../links/ui/ConnectIntegrationTip.svelte";
import LinkStatusesIndicator from "../links/ui/LinkStatusesIndicator.svelte";
import { isAssignedAs } from "../model/assignees";
import type { Ticket, TicketScope } from "../model/types";
import { createTicketAssigneeFilter } from "../state/ticketAssigneeFilter.svelte";
import type { TicketPeople } from "../state/ticketPeople.svelte";
import { TicketSearch } from "../state/ticketSearch.svelte";
import { createTicketSorting } from "../state/ticketSorting.svelte";
import { createTicketReveal } from "../state/ticketToShow.svelte";
import HiddenTicketsNote from "./HiddenTicketsNote.svelte";
import TicketAssigneeFilterMenu from "./TicketAssigneeFilterMenu.svelte";
import TicketCreateSection from "./TicketCreateSection.svelte";
import TicketList from "./TicketList.svelte";
import TicketPanelFilters from "./TicketPanelFilters.svelte";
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
  /** Whose tickets the page shows, if it lets the user choose: in place of their assignee. */
  people?: TicketPeople;
};
const {
  scope,
  tickets,
  tags,
  selectedTagId,
  onSelectedTagChanged,
  linksProblems,
  people,
}: TicketPanelProps = $props();

const searching = new TicketSearch(
  () => tickets.data ?? [],
  () => tags,
);
const assigneeFilter = createTicketAssigneeFilter();
const sorting = createTicketSorting(() => scope);
const filteredTickets = $derived(
  searching.filter(
    (tickets.data ?? []).filter(
      (ticket) =>
        (!people || people.isShown(ticket)) &&
        (!selectedTagId || ticket.tagIds.includes(selectedTagId)) &&
        isAssignedAs(ticket, assigneeFilter.applied),
    ),
  ),
);
const shownTickets = $derived(sorting.apply(filteredTickets));
/** Not when they're sorted otherwise, nor while a search or a filter hides some of them, among which dropped tickets could land. */
const reorderable = $derived(
  sorting.current === "manual" &&
    !searching.active &&
    !people?.filter.isActive &&
    !selectedTagId &&
    !assigneeFilter.applied,
);

createTicketReveal({
  scope: () => scope,
  isReady: () => tickets.isSuccess && !people?.filter.isPending,
  all: () => tickets.data ?? [],
  filtered: () => filteredTickets,
  shown: () => shownTickets,
  clearFilters: () => {
    people?.filter.clear();
    onSelectedTagChanged(null);
    assigneeFilter.pick(null);
    searching.clear();
  },
  configureStatuses: () => (sorting.configuring = true),
});

const filterSelectedTags = $derived(
  [tags.find(({ id }) => id === selectedTagId) ?? null].filter(isDefined),
);
/** Only when the filters are what empty the list: otherwise, there are no tickets at all. */
const hasTickets = $derived((tickets.data?.length ?? 0) > 0);
const emptyFilterTag = $derived(
  hasTickets ? (filterSelectedTags[0] ?? null) : null,
);
const emptyAssignee = $derived(hasTickets ? assigneeFilter.applied : null);
const emptyPeople = $derived(
  hasTickets && people?.filter.isActive ? people.filter.absence : null,
);
const emptySearchQuery = $derived(
  hasTickets && searching.active ? searching.query.trim() : null,
);
</script>

<!-- Takes the width left by the side panel -->
<Page scroll={false} padding="lg" gap="none">
  <FilterBar label="Filter the tickets" class="m-2">
    {#snippet search()}
      <SearchField bind:value={searching.query} label="Search tickets" shortcut />
    {/snippet}
    {#snippet filters()}
      <TicketSortMenu {sorting} />
      {#if !people}
        <TicketAssigneeFilterMenu filter={assigneeFilter} />
      {/if}
    {/snippet}
    {#snippet applied()}
      <TicketPanelFilters
        selectedTags={filterSelectedTags}
        onDismissedTag={(id) => {
          if (id === selectedTagId) onSelectedTagChanged(null);
        }}
      />
    {/snippet}
    {#snippet end()}
      {#if problemEntries(linksProblems).length > 0}
        <LinkStatusesIndicator
          problems={linksProblems ?? {}}
          links={tickets.data?.flatMap((ticket) => ticket.links) ?? []}
        />
      {/if}
    {/snippet}
  </FilterBar>
  <TicketCreateSection {scope} />
  {#if scope.kind === "day"}
    <UnfinishedTicketsBanner day={scope.day} {tags} />
  {/if}
  {#if tickets.isPending || people?.filter.isPending}
    <LoadingState />
  {:else if tickets.isError || people?.filter.error}
    <ErrorState
      title="Could not load the tickets"
      detail={String(tickets.error ?? people?.filter.error)}
    />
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
        filter={people?.filter.key}
      />
      <ConnectIntegrationTip tickets={tickets.data ?? []} />
    {:else}
      <!-- Keyed by the case, so switching between cases replays the entrance, but typing a search doesn't -->
      {#key `${emptySearchQuery !== null}:${emptyFilterTag?.id}:${emptyAssignee?.assignee}:${emptyPeople}`}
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
          filterPeople={emptyPeople}
          onClearPeople={people?.filter.clear}
          searchQuery={emptySearchQuery}
          onClearSearch={() => searching.clear()}
        />
      {/key}
    {/if}
  {/if}
</Page>
