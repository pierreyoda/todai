<script lang="ts">
import type { CreateQueryResult } from "@tanstack/svelte-query";
import { type ProviderProblems, problemEntries } from "#core/integrations";
import type { Tag } from "#domains/tags";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import { isDefined } from "#shared/utils/isDefined.ts";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import ConnectIntegrationTip from "../../links/ui/ConnectIntegrationTip.svelte";
import LinkStatusesIndicator from "../../links/ui/LinkStatusesIndicator.svelte";
import { isAssignedAs } from "../../model/assignees";
import type { Ticket, TicketScope } from "../../model/types";
import { createTicketAssigneeFilter } from "../../state/ticketAssigneeFilter.svelte";
import { createTicketPeople } from "../../state/ticketPeople.svelte";
import { TicketSearch } from "../../state/ticketSearch.svelte";
import { createTicketSorting } from "../../state/ticketSorting.svelte";
import { STATUS_FROM_NOTION } from "../../sync/model/synced";
import HiddenTicketsNote from "../../ui/HiddenTicketsNote.svelte";
import TicketAssigneeFilterMenu from "../../ui/TicketAssigneeFilterMenu.svelte";
import TicketCreateSection from "../../ui/TicketCreateSection.svelte";
import TicketPanelFilters from "../../ui/TicketPanelFilters.svelte";
import TicketPeopleFilter from "../../ui/TicketPeopleFilter.svelte";
import TicketSortMenu from "../../ui/TicketSortMenu.svelte";
import TicketsEmptyState from "../../ui/TicketsEmptyState.svelte";
import UnfinishedTicketsBanner from "../../ui/UnfinishedTicketsBanner.svelte";
import { createMoveOnBoardMutation } from "../api/mutations";
import {
  BOARD_COLUMNS,
  type BoardDrop,
  boardColumns,
  isDecidedByNotion,
  planDrop,
} from "../model/board";
import BoardColumn from "./BoardColumn.svelte";

type TicketBoardProps = {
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
}: TicketBoardProps = $props();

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
/**
 * Not when they're sorted otherwise, nor while a search or a filter hides some of them, among which dropped tickets could land: they then only change
 * column.
 */
const reorderable = $derived(
  sorting.current === "manual" &&
    !search.active &&
    !people.isMineOnly &&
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
    return;
  }
  const move = planDrop(allTickets, id, boardDrop, { reorder: reorderable });
  if (ticket && move) moveOnBoard.mutate({ ticket, move });
};

const filterSelectedTags = $derived(
  [tags.find(({ id }) => id === selectedTagId) ?? null].filter(isDefined),
);
/** Only when the filters are what empty the board: otherwise, there are no tickets at all. */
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
  {:else if filteredTickets.length > 0}
    <HiddenTicketsNote
      count={filteredTickets.length - shownTickets.length}
      {sorting}
    />
    <!-- Scrolls on its own, sideways too when the window is narrow -->
    <div class="board">
      {#each BOARD_COLUMNS as column (column)}
        <BoardColumn
          {column}
          tickets={columns[column]}
          {scope}
          {tags}
          {reorderable}
          onDrop={(id, next) => drop(id, { column, next })}
        />
      {/each}
    </div>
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
</section>

<style lang="postcss">
  @reference "tailwindcss";

  .container {
    /* Takes the width left by the side panel */
    @apply flex h-full min-w-0 flex-1 flex-col p-4;
  }

  .toolbar {
    @apply flex items-center gap-2 p-2;
  }

  .board {
    /* Columns as tall as the space left, side by side, never narrower than a card */
    @apply grid min-h-0 flex-1 grid-cols-[repeat(4,minmax(15rem,1fr))] gap-3 overflow-auto p-2;
  }

  .status {
    @apply p-2 text-sm text-slate-700;
  }
  .error {
    @apply p-2 text-sm text-red-300;
  }
</style>
