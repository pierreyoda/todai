<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { untrack } from "svelte";
import type { Day, Month } from "#core/time";
import {
  addMonths,
  dateToTodaiDate,
  formatMonth,
  monthOf,
  monthsBetween,
} from "#core/time";
import { noteMonthsQueryOptions } from "#domains/notes";
import type { Tag } from "#domains/tags";
import {
  revealTicket,
  tellHidden,
  ticketMonthsQueryOptions,
  ticketToShow,
} from "#domains/tickets";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconMagnifyingGlass from "#shared/ui/icons/IconMagnifyingGlass.svelte";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import EmptyState from "#shared/ui/organisms/EmptyState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { formatMatchCounts, formatTicketCounts } from "../model/counts";
import { CalendarSearch } from "../state/calendarSearch.svelte";
import CalendarMonth from "./CalendarMonth.svelte";
import UnplannedMatches from "./UnplannedMatches.svelte";

/**
 * History of the tickets and notes, month by month, most recent first: from the current month back to the one of the
 * earliest ticket or note. The current and previous months are initially expanded (unless they have neither), which
 * loads their tickets and notes; the others load theirs when first expanded.
 *
 * Searching shows only the months, weeks and days having matches instead, expanded, future ones included, after the
 * matching tickets without a day: kept aside meanwhile, the history is shown again as it was once the search is
 * cleared.
 */
type VerticalCalendarProps = {
  tags: readonly Tag[];
  selectedTagId: Tag["id"] | null;
  /** Fixed once mounted, like the day of the tickets panel. */
  today?: Day;
};
const {
  tags,
  selectedTagId,
  today = dateToTodaiDate(new Date()),
}: VerticalCalendarProps = $props();

// svelte-ignore state_referenced_locally: fixed once mounted
const currentMonth = monthOf(today);
const previousMonth = addMonths(currentMonth, -1);

const search = new CalendarSearch();

const ticketMonths = createQuery(() => ticketMonthsQueryOptions);
const noteMonths = createQuery(() => noteMonthsQueryOptions);

const statsByMonth = $derived(
  new Map((ticketMonths.data ?? []).map((stats) => [stats.month, stats])),
);
const monthsWithNotes = $derived(new Set(noteMonths.data ?? []));
/** Future months are left out; the current one is always listed, even without tickets or notes. */
const months = $derived.by(() => {
  const earliest = [ticketMonths.data?.at(-1)?.month, noteMonths.data?.at(-1)]
    .filter((month) => month !== undefined)
    .sort()[0];
  const oldest = earliest && earliest < currentMonth ? earliest : currentMonth;
  return monthsBetween(currentMonth, oldest);
});

/** Those that were opened or closed since the page is there. */
const toggled = $state<Record<Month, boolean>>({});
const isOpen = (month: Month, hasContent: boolean) =>
  toggled[month] ??
  (hasContent && (month === currentMonth || month === previousMonth));

let told: number | undefined;
// There is nothing to do about it from another page
$effect(() => () => {
  if (told !== undefined) toasts.dismiss(told);
});
// The week of the ticket then shows it, unless only the matches of a search are there: before the effect of the week
$effect.pre(() => {
  const asked = ticketToShow.inCalendar;
  if (!asked) return;
  const { ticket, day } = asked;
  untrack(() => {
    if (!search.active) {
      toggled[monthOf(day)] = true;
      return;
    }
    ticketToShow.clear();
    if (search.matches?.tickets.has(ticket.id)) {
      void revealTicket(ticket.id);
      return;
    }
    told = tellHidden(ticket, "the search", {
      label: "Show it",
      onClick: () => {
        search.clear();
        ticketToShow.show(ticket, { kind: "calendar", day });
      },
    });
  });
});

let searchField = $state<HTMLInputElement>();
const clearSearch = () => {
  search.clear();
  // The button that had the focus is gone
  searchField?.focus();
};
</script>

<SearchField
  bind:value={search.query}
  bind:ref={searchField}
  label="Search tickets and notes"
  shortcut
  pending={search.slow}
  class="max-w-xs"
/>

{#if search.active}
  {@const matches = search.matches}
  {#if search.error}
    <InlineMessage tone="danger" variant="plain" class="my-1.5 ml-8">
      {String(search.error)}
    </InlineMessage>
  {:else if !matches}
    <LoadingState label="Searching…" size="sm" class="ml-8" />
  {:else if matches.months.length === 0 && matches.withoutDay.length === 0}
    <EmptyState
      role="status"
      icon={IconMagnifyingGlass}
      tone="neutral"
      title={`No tickets or notes match “${search.searchedQuery}”`}
      hint="Searched in the titles and descriptions of all the tickets, and in your notes."
      class="my-8"
    >
      {#snippet actions()}
        <Button variant="secondary" onclick={clearSearch}>
          Clear the search
        </Button>
      {/snippet}
    </EmptyState>
  {:else}
    <Stack gap="xs" aria-busy={search.outdated}>
      {#if matches.withoutDay.length > 0}
        <Collapse
          open
          level={2}
          heading="Without a day"
          summary={formatMatchCounts(matches.withoutDay.length, 0)}
        >
          <UnplannedMatches {matches} {tags} {selectedTagId} {today} />
        </Collapse>
      {/if}
      {#each matches.months as { month, ticketCount, noteCount } (month)}
        <Collapse
          open
          level={2}
          heading={formatMonth(month)}
          summary={formatMatchCounts(ticketCount, noteCount)}
        >
          <CalendarMonth {month} {tags} {selectedTagId} {today} {matches} />
        </Collapse>
      {/each}
      {#if matches.truncated}
        <Text level="muted" class="my-1.5 ml-8">
          Only the best matches are shown: add words to narrow the search.
        </Text>
      {/if}
    </Stack>
  {/if}
{/if}

<!-- Hidden rather than removed while searching, so that it's shown again as it was -->
{#if ticketMonths.isPending || noteMonths.isPending}
  <LoadingState size="sm" class="ml-8" hidden={search.active} />
{:else if ticketMonths.isError || noteMonths.isError}
  <InlineMessage
    tone="danger"
    variant="plain"
    class="my-1.5 ml-8"
    hidden={search.active}
  >
    {String(ticketMonths.error ?? noteMonths.error)}
  </InlineMessage>
{:else}
  <Stack gap="xs" hidden={search.active}>
    {#each months as month (month)}
      {@const stats = statsByMonth.get(month)}
      {@const hasContent = !!stats || monthsWithNotes.has(month)}
      <Collapse
        bind:open={
          () => isOpen(month, hasContent),
          (open) => (toggled[month] = open)
        }
        level={2}
        heading={formatMonth(month)}
        summary={stats
          ? formatTicketCounts(stats.count, stats.completedCount)
          : "No tickets"}
      >
        {#if hasContent}
          <CalendarMonth {month} {tags} {selectedTagId} {today} />
        {:else}
          <!-- Nothing to load -->
          <Text level="muted" class="my-1.5 ml-8">No tickets</Text>
        {/if}
      </Collapse>
    {/each}
  </Stack>
{/if}
