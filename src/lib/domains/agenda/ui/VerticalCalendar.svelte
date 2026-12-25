<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Day } from "#core/time";
import {
  addMonths,
  dateToTodaiDate,
  formatMonth,
  monthOf,
  monthsBetween,
} from "#core/time";
import { noteMonthsQueryOptions } from "#domains/notes";
import type { Tag } from "#domains/tags";
import { ticketMonthsQueryOptions } from "#domains/tickets";
import Button from "#shared/ui/atoms/Button.svelte";
import IconMagnifyingGlass from "#shared/ui/icons/IconMagnifyingGlass.svelte";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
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
</script>

<div class="toolbar">
  <SearchField
    bind:value={search.query}
    label="Search tickets and notes"
    focusShortcut
    class="w-full max-w-xs"
  />
</div>

{#if search.active}
  {@const matches = search.matches}
  {#if search.error}
    <p class="status error" role="alert">{String(search.error)}</p>
  {:else if !matches}
    <p class="status">Searching…</p>
  {:else if matches.months.length === 0 && matches.withoutDay.length === 0}
    <div class="no-matches" role="status">
      <div class="no-matches-icon" aria-hidden="true">
        <IconMagnifyingGlass class="size-7" />
      </div>
      <h2 class="no-matches-title">
        No tickets or notes match “{search.searchedQuery}”
      </h2>
      <p class="no-matches-hint">
        Searched in the titles and descriptions of all the tickets, and in your
        notes.
      </p>
      <Button variant="secondary" class="mt-2" onclick={() => search.clear()}>
        Clear the search
      </Button>
    </div>
  {:else}
    <div
      class={["calendar", search.outdated && "outdated"]}
      aria-busy={search.outdated}
    >
      {#if matches.withoutDay.length > 0}
        <Collapse open headingLevel={2}>
          {#snippet summary()}
            <span class="summary">
              <span>Without a day</span>
              <span class="counts">
                {formatMatchCounts(matches.withoutDay.length, 0)}
              </span>
            </span>
          {/snippet}
          <UnplannedMatches {matches} {tags} {selectedTagId} {today} />
        </Collapse>
      {/if}
      {#each matches.months as { month, ticketCount, noteCount } (month)}
        <Collapse open headingLevel={2}>
          {#snippet summary()}
            <span class="summary">
              <span>{formatMonth(month)}</span>
              <span class="counts">
                {formatMatchCounts(ticketCount, noteCount)}
              </span>
            </span>
          {/snippet}
          <CalendarMonth {month} {tags} {selectedTagId} {today} {matches} />
        </Collapse>
      {/each}
      {#if matches.truncated}
        <p class="status">
          Only the best matches are shown: add words to narrow the search.
        </p>
      {/if}
    </div>
  {/if}
{/if}

<!-- Hidden rather than removed while searching, so that it's shown again as it was -->
{#if ticketMonths.isPending || noteMonths.isPending}
  <p class="status" hidden={search.active}>Loading…</p>
{:else if ticketMonths.isError || noteMonths.isError}
  <p class="status error" role="alert" hidden={search.active}>
    {String(ticketMonths.error ?? noteMonths.error)}
  </p>
{:else}
  <div class="calendar" hidden={search.active}>
    {#each months as month (month)}
      {@const stats = statsByMonth.get(month)}
      {@const hasContent = !!stats || monthsWithNotes.has(month)}
      <Collapse
        open={hasContent && (month === currentMonth || month === previousMonth)}
        headingLevel={2}
      >
        {#snippet summary()}
          <span class="summary">
            <span>{formatMonth(month)}</span>
            <span class="counts">
              {stats
                ? formatTicketCounts(stats.count, stats.completedCount)
                : "No tickets"}
            </span>
          </span>
        {/snippet}
        {#if hasContent}
          <CalendarMonth {month} {tags} {selectedTagId} {today} />
        {:else}
          <!-- Nothing to load -->
          <p class="status">No tickets</p>
        {/if}
      </Collapse>
    {/each}
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .toolbar {
    @apply flex items-center pb-2;
  }

  .calendar {
    @apply w-full flex flex-col gap-1 transition-opacity;
    &[hidden] {
      @apply hidden;
    }
  }

  /* While the next query is searched: shown a bit later, so that fast searches don't flicker */
  .outdated {
    @apply opacity-60 delay-150;
  }

  .no-matches {
    @apply flex flex-col items-center gap-2 px-8 py-16 text-center;
  }

  .no-matches-icon {
    @apply mb-2 flex size-16 items-center justify-center rounded-full text-slate-400;
    @apply bg-[radial-gradient(circle,color-mix(in_oklab,var(--color-slate-400)_15%,transparent),transparent_70%)] ring-1 ring-white/10 ring-inset;
  }

  .no-matches-title {
    @apply text-lg font-semibold text-white;
  }

  .no-matches-hint {
    @apply max-w-xs text-sm text-slate-400;
  }

  .summary {
    @apply flex items-baseline justify-between gap-2;
  }

  .counts {
    @apply shrink-0 text-xs font-medium text-slate-400 tabular-nums;
  }

  .status {
    @apply px-2 py-1.5 pl-8 text-sm text-slate-400;
  }

  .error {
    @apply text-red-400;
  }
</style>
