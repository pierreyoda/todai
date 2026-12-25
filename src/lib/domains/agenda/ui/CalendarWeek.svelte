<script lang="ts">
import { untrack } from "svelte";
import type { Day } from "#core/time";
import { formatDay, formatFullDay, formatWeek, type Week } from "#core/time";
import type { Note, TeamNote } from "#domains/notes";
import { NoteMarker, notePath, TeamNotesMarker } from "#domains/notes";
import type { Tag } from "#domains/tags";
import type { DayTicket } from "#domains/tickets";
import {
  revealTicket,
  TicketSummaryItem,
  ticketToShow,
} from "#domains/tickets";
import Count from "#shared/ui/atoms/Count.svelte";
import Dot from "#shared/ui/atoms/Dot.svelte";
import Highlight from "#shared/ui/atoms/Highlight.svelte";
import Icon from "#shared/ui/atoms/Icon.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Pressable from "#shared/ui/atoms/Pressable.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import DayColumn from "#shared/ui/organisms/DayColumn.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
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

$effect(() => {
  const id = ticketToShow.inCalendar?.ticket.id;
  if (!id || matches || !tickets.some((ticket) => ticket.id === id)) return;
  untrack(() => {
    ticketToShow.clear();
    open = true;
    void revealTicket(id);
  });
});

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

{#snippet summary()}
  {#if selectedTag && selectedTagCount > 0}
    <Inline as="span" gap="xs">
      <Dot color={selectedTag.color} />
      <Count
        value={selectedTagCount}
        level="strong"
        label={`${selectedTagCount} tagged ${selectedTag.name}`}
      />
    </Inline>
  {/if}
  {#if matches}
    {formatMatchCounts(tickets.length, matchingNotesCount)}
  {:else}
    {tickets.length > 0 ? formatTicketCounts(tickets.length, completedCount) : "No tickets"}
  {/if}
{/snippet}

<Collapse bind:open level={3} heading={formatWeek(week)} {summary}>
  <Stack class="mt-1 mb-2 ml-6">
    {#each days as [day, { tickets: dayTickets, note, teamNotes }] (day)}
      {@const noteExcerpt = matches?.notes.get(day)}
      {#snippet markers()}
        {#if note}
          <NoteMarker {note} {today} />
        {/if}
        {#if teamNotes.length > 0}
          <TeamNotesMarker {day} notes={teamNotes} {today} />
        {/if}
      {/snippet}
      {#snippet addNote()}
        <IconButton
          icon={IconDocumentText}
          label={`Add a note for ${formatFullDay(day)}`}
          size="xs"
          href={notePath(day, today)}
        />
      {/snippet}
      {#snippet content()}
        {#if noteExcerpt}
          <Pressable href={notePath(day, today)}>
            <Icon icon={IconDocumentText} tone="neutral" />
            <VisuallyHidden>Note of {formatFullDay(day)}:</VisuallyHidden>
            <Text as="span" truncate><Highlight parts={noteExcerpt} /></Text>
          </Pressable>
        {/if}
        {#if dayTickets.length > 0}
          <List items={dayTickets}>
            {#snippet item(ticket)}
              {@const match = matches?.tickets.get(ticket.id)}
              <TicketSummaryItem
                item={ticket}
                {tags}
                {selectedTagId}
                {today}
                titleParts={match?.title}
                excerptParts={match?.excerpt}
              />
            {/snippet}
          </List>
        {/if}
      {/snippet}
      <!-- Without tickets, it's listed for its note -->
      <DayColumn
        label={formatDay(day)}
        fullLabel={formatFullDay(day)}
        actions={note || teamNotes.length > 0 ? markers : undefined}
        extraActions={note ? undefined : addNote}
        children={noteExcerpt || dayTickets.length > 0 ? content : undefined}
        empty="No tickets"
      />
    {/each}
  </Stack>
</Collapse>
