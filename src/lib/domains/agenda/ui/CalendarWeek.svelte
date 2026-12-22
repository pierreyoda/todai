<script lang="ts">
import type { Day } from "#core/time";
import { formatDay, formatFullDay, formatWeek, type Week } from "#core/time";
import type { Note, TeamNote } from "#domains/notes";
import { NoteMarker, notePath, TeamNotesMarker } from "#domains/notes";
import type { Tag } from "#domains/tags";
import type { DayTicket } from "#domains/tickets";
import { TicketSummaryItem } from "#domains/tickets";
import Collapse from "#shared/ui/Collapse.svelte";
import HighlightedText from "#shared/ui/HighlightedText.svelte";
import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
import { formatMatchCounts, formatTicketCounts } from "../model/counts";
import type { CalendarMatches } from "../model/search";

type CalendarWeekProps = {
  week: Week;
  /** The tickets of `week`, by day then in display order. */
  tickets: readonly DayTicket[];
  /** The notes of `week`: their days are listed too, even without tickets. */
  notes?: readonly Note[];
  /** Those that teammates share, by day: as `notes`. */
  teamNotes?: readonly TeamNote[];
  tags: readonly Tag[];
  selectedTagId: Tag["id"] | null;
  today: Day;
  /** Initial state. */
  open?: boolean;
  /**
   * While searching: `tickets` are the matching ones, and only the days having matches are listed, the matches
   * highlighted.
   */
  matches?: CalendarMatches | null;
};
const {
  week,
  tickets,
  notes = [],
  teamNotes = [],
  tags,
  selectedTagId,
  today,
  open: initiallyOpen = false,
  matches = null,
}: CalendarWeekProps = $props();
// svelte-ignore state_referenced_locally: `open` is only the initial state
let open = $state(initiallyOpen);

/** Most recent day first, with its tickets in display order, its note, if any, and those of teammates. */
const days = $derived.by(() => {
  const byDay = new Map<
    Day,
    { tickets: DayTicket[]; note?: Note; teamNotes: TeamNote[] }
  >();
  const dayOf = (day: Day) => {
    let entry = byDay.get(day);
    if (!entry) {
      entry = { tickets: [], teamNotes: [] };
      byDay.set(day, entry);
    }
    return entry;
  };
  for (const ticket of tickets) dayOf(ticket.day).tickets.push(ticket);
  for (const note of notes) {
    // While searching, a day isn't listed only for its note, unless it matches
    if (matches && !matches.notes.has(note.day) && !byDay.has(note.day)) {
      continue;
    }
    dayOf(note.day).note = note;
  }
  for (const note of teamNotes) {
    // They aren't searched
    if (!matches || byDay.has(note.day)) dayOf(note.day).teamNotes.push(note);
  }
  return [...byDay].sort(([a], [b]) => b.localeCompare(a));
});
const completedCount = $derived(
  tickets.filter((ticket) => ticket.completed).length,
);
const matchingNotesCount = $derived(
  matches ? notes.filter((note) => matches.notes.has(note.day)).length : 0,
);

/** Shows which weeks have tickets with the selected tag, even collapsed. */
const selectedTag = $derived(tags.find((tag) => tag.id === selectedTagId));
const selectedTagCount = $derived(
  selectedTag
    ? tickets.filter((ticket) => ticket.tagIds.includes(selectedTag.id)).length
    : 0,
);
</script>

<Collapse bind:open headingLevel={3}>
  {#snippet summary()}
    <span class="summary">
      <span>{formatWeek(week)}</span>
      <span class="counts">
        {#if selectedTag && selectedTagCount > 0}
          <span class="tagged" style:--tag-color={selectedTag.color}>
            <span class="tagged-dot" aria-hidden="true"></span>
            {selectedTagCount}<span class="sr-only">
              tagged {selectedTag.name}</span
            >
          </span>
        {/if}
        {#if matches}
          {formatMatchCounts(tickets.length, matchingNotesCount)}
        {:else}
          {tickets.length > 0 ? formatTicketCounts(tickets.length, completedCount) : "No tickets"}
        {/if}
      </span>
    </span>
  {/snippet}
  <div class="days">
    {#each days as [day, { tickets: dayTickets, note, teamNotes }] (day)}
      {@const noteExcerpt = matches?.notes.get(day)}
      <section class="day-section">
        <div class="day-header">
          <h4 class="day">{formatDay(day)}</h4>
          {#if note}
            <NoteMarker {note} {today} />
          {:else}
            <!-- Where its note's marker would be, grayed: shown with the day's hover or focus -->
            <a
              class="add-note"
              href={notePath(day, today)}
              title="Add a note"
              aria-label={`Add a note for ${formatFullDay(day)}`}
            >
              <IconDocumentText />
            </a>
          {/if}
          {#if teamNotes.length > 0}
            <TeamNotesMarker {day} notes={teamNotes} {today} />
          {/if}
        </div>
        {#if noteExcerpt}
          <a
            class="note-excerpt"
            href={notePath(day, today)}
            aria-label={`Open the note of ${formatFullDay(day)}`}
          >
            <IconDocumentText class="note-excerpt-icon" />
            <span class="note-excerpt-text"><HighlightedText parts={noteExcerpt} /></span>
          </a>
        {/if}
        {#if dayTickets.length > 0}
          <ul>
            {#each dayTickets as item (item.id)}
              {@const match = matches?.tickets.get(item.id)}
              <TicketSummaryItem
                {item}
                {tags}
                {selectedTagId}
                {today}
                titleParts={match?.title}
                excerptParts={match?.excerpt}
              />
            {/each}
          </ul>
        {:else if !noteExcerpt}
          <!-- Listed for its note -->
          <p class="no-tickets">No tickets</p>
        {/if}
      </section>
    {/each}
  </div>
</Collapse>

<style lang="postcss">
  @reference "tailwindcss";

  .summary {
    @apply flex items-baseline justify-between gap-2;
  }

  .counts {
    @apply flex shrink-0 items-center gap-2 text-xs font-medium text-slate-400 tabular-nums;
  }

  .tagged {
    @apply flex items-center gap-1 text-white;
    .tagged-dot {
      @apply size-1.5 rounded-full bg-(--tag-color);
    }
  }

  .days {
    @apply flex flex-col gap-2 pt-1 pb-2 pl-6;
  }

  /* The day, and its note's marker right after it: as tall as the marker, whether the day has a note or not */
  .day-header {
    @apply flex h-5 items-center gap-1 px-2;
  }

  .day {
    @apply text-xs font-medium text-slate-400;
  }

  /* As the note's marker, in its box, grayed until hovered */
  .add-note {
    @apply flex h-5.5 w-6 shrink-0 items-center justify-center rounded-md text-slate-500 opacity-0 transition;
    @apply hover:bg-white/10 hover:text-slate-300;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
    > :global(svg) {
      @apply size-3.5;
    }
  }
  .day-section:hover .add-note,
  .day-section:focus-within .add-note {
    @apply opacity-100;
  }

  /* As a ticket's row: the note's icon where a ticket's checkbox is */
  .note-excerpt {
    @apply flex min-w-0 items-center gap-2 rounded-md px-2 py-1 text-sm text-slate-300 transition;
    @apply hover:bg-white/5 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
    > :global(.note-excerpt-icon) {
      @apply size-4 shrink-0 text-slate-500;
    }
  }

  .note-excerpt-text {
    @apply min-w-0 truncate;
  }

  /* As a ticket's row */
  .no-tickets {
    @apply px-2 py-1 text-sm text-slate-500;
  }
</style>
