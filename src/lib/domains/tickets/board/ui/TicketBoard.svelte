<script lang="ts">
import type { CreateQueryResult } from "@tanstack/svelte-query";
import { type ProviderProblems, problemEntries } from "#core/integrations";
import type { Tag } from "#domains/tags";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import { keepDragFocus } from "#shared/ui/behaviors/dragAndDrop.ts";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import FilterBar from "#shared/ui/organisms/FilterBar.svelte";
import KanbanBoard from "#shared/ui/organisms/KanbanBoard.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Page from "#shared/ui/wrappers/Page.svelte";
import { isDefined } from "#shared/utils/isDefined.ts";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import ConnectIntegrationTip from "../../links/ui/ConnectIntegrationTip.svelte";
import LinkStatusesIndicator from "../../links/ui/LinkStatusesIndicator.svelte";
import { isAssignedAs } from "../../model/assignees";
import type { Ticket, TicketScope } from "../../model/types";
import { createTicketAssigneeFilter } from "../../state/ticketAssigneeFilter.svelte";
import type { TicketPeople } from "../../state/ticketPeople.svelte";
import { TicketSearch } from "../../state/ticketSearch.svelte";
import { createTicketSorting } from "../../state/ticketSorting.svelte";
import { createTicketReveal } from "../../state/ticketToShow.svelte";
import { STATUS_FROM_NOTION } from "../../sync/model/synced";
import HiddenTicketsNote from "../../ui/HiddenTicketsNote.svelte";
import TicketAssigneeFilterMenu from "../../ui/TicketAssigneeFilterMenu.svelte";
import TicketCreateSection from "../../ui/TicketCreateSection.svelte";
import TicketPanelFilters from "../../ui/TicketPanelFilters.svelte";
import TicketSortMenu from "../../ui/TicketSortMenu.svelte";
import TicketsEmptyState from "../../ui/TicketsEmptyState.svelte";
import UnfinishedTicketsBanner from "../../ui/UnfinishedTicketsBanner.svelte";
import { createMoveOnBoardMutation } from "../api/mutations";
import {
  BOARD_COLUMNS,
  type BoardColumn as BoardColumnId,
  type BoardDrop,
  boardColumns,
  COLUMN_TITLES,
  isDecidedByNotion,
  planDrop,
} from "../model/board";
import BoardColumn from "./BoardColumn.svelte";
import { BOARD_DROP_GROUP } from "./dragging";

type TicketBoardProps = {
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
}: TicketBoardProps = $props();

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
/**
 * Not when they're sorted otherwise, nor while a search or a filter hides some of them, among which dropped tickets could land: they then only change
 * column.
 */
const reorderable = $derived(
  sorting.current === "manual" &&
    !searching.active &&
    !people?.filter.isActive &&
    !selectedTagId &&
    !assigneeFilter.applied,
);
const shownTickets = $derived(sorting.apply(filteredTickets));
const columns = $derived(boardColumns(shownTickets));

const moveOnBoard = createMoveOnBoardMutation(() => scope);
const drop = (id: Ticket["id"], boardDrop: BoardDrop) => {
  // Planned among all of the view's tickets, as they're stored
  const allTickets = tickets.data ?? [];
  const ticket = allTickets.find((other) => other.id === id);
  if (ticket && isDecidedByNotion(ticket, boardDrop.column)) {
    toasts.show(`${STATUS_FROM_NOTION}: “${ticket.title}” can't move there`);
    return false;
  }
  const move = planDrop(allTickets, id, boardDrop, { reorder: reorderable });
  if (ticket && move) moveOnBoard.mutate({ ticket, move });
  return !!move;
};

/** Told to screen readers after a move from the menu of a card: the board tells the drags. */
let told = $state("");
/** Moves a ticket to the end of a column, as if it was dropped there. */
const moveTo = ({ id, title }: Ticket, column: BoardColumnId) => {
  // Its card goes to another column, with the focus
  keepDragFocus(id, BOARD_DROP_GROUP);
  if (drop(id, { column }))
    told = `“${title}” moved to ${COLUMN_TITLES[column]}`;
};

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
/** Only when the filters are what empty the board: otherwise, there are no tickets at all. */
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
  {:else if filteredTickets.length > 0}
    <HiddenTicketsNote
      count={filteredTickets.length - shownTickets.length}
      {sorting}
    />
    <!-- Scrolls on its own, sideways too when the window is narrow -->
    <KanbanBoard label="Tickets by status" class="m-2">
      {#each BOARD_COLUMNS as column (column)}
        <BoardColumn
          {column}
          tickets={columns[column]}
          {scope}
          {tags}
          {reorderable}
          filter={people?.filter.key}
          onDrop={(id, next) => drop(id, { column, next })}
          onMove={moveTo}
        />
      {/each}
    </KanbanBoard>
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
</Page>
<VisuallyHidden role="status">{told}</VisuallyHidden>
