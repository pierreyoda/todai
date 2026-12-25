<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Day, Month } from "#core/time";
import { monthBounds, weekOf, weeksOfMonth } from "#core/time";
import { monthNotesQueryOptions, teamNotesQueryOptions } from "#domains/notes";
import type { Tag } from "#domains/tags";
import { monthTicketsQueryOptions } from "#domains/tickets";
import Text from "#shared/ui/atoms/Text.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import type { CalendarMatches } from "../model/search";
import CalendarWeek from "./CalendarWeek.svelte";

/** Content of a month: loads its tickets and notes when created, i.e. when the month is first expanded. */
type CalendarMonthProps = {
  month: Month;
  tags: readonly Tag[];
  selectedTagId: Tag["id"] | null;
  today: Day;
  /** While searching: only its matching tickets, and the days having matches, are shown, their weeks expanded. */
  matches?: CalendarMatches | null;
};
const {
  month,
  tags,
  selectedTagId,
  today,
  matches = null,
}: CalendarMonthProps = $props();

const tickets = createQuery(() => monthTicketsQueryOptions(month));
// Without them if they can't be loaded: the tickets are still worth showing
const notes = createQuery(() => monthNotesQueryOptions(month));
const teamNotes = createQuery(() =>
  teamNotesQueryOptions(...monthBounds(month)),
);
const currentWeekStart = $derived(weekOf(today).start);

const shownTickets = $derived(
  matches
    ? (tickets.data ?? []).filter((ticket) => matches.tickets.has(ticket.id))
    : (tickets.data ?? []),
);
/** Most recent first, without the ones having neither tickets nor notes (or, while searching, matches). */
const weeks = $derived(
  weeksOfMonth(month)
    .map((week) => ({
      week,
      tickets: shownTickets.filter(
        (ticket) => ticket.day >= week.start && ticket.day <= week.end,
      ),
      notes: (notes.data ?? []).filter(
        (note) => note.day >= week.start && note.day <= week.end,
      ),
      teamNotes: (teamNotes.data ?? []).filter(
        (note) => note.day >= week.start && note.day <= week.end,
      ),
    }))
    .filter(
      (week) =>
        week.tickets.length > 0 ||
        (matches
          ? week.notes.some((note) => matches.notes.has(note.day))
          : week.notes.length > 0 || week.teamNotes.length > 0),
    )
    .reverse(),
);
</script>

{#if tickets.isPending || notes.isPending || teamNotes.isPending}
  <LoadingState size="sm" class="ml-8" />
{:else if tickets.isError}
  <InlineMessage tone="danger" variant="plain" class="my-1.5 ml-8">
    {String(tickets.error)}
  </InlineMessage>
{:else if weeks.length === 0}
  <!-- While searching, its matches can be outdated, e.g. moved to another month: about to be searched again -->
  <Text level="muted" class="my-1.5 ml-8">
    {matches ? "No matches" : "No tickets"}
  </Text>
{:else}
  <Stack gap="none" class="ml-4">
    {#each weeks as { week, tickets, notes, teamNotes } (week.start)}
      <CalendarWeek
        {week}
        {notes}
        {teamNotes}
        {tickets}
        {tags}
        {selectedTagId}
        {today}
        {matches}
        open={!!matches || week.start === currentWeekStart}
      />
    {/each}
  </Stack>
{/if}
