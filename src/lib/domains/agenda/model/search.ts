import type { Day, Month } from "#core/time";
import { monthOf } from "#core/time";
import type { Ticket } from "#domains/tickets";
import type { TextPart } from "#shared/utils/textParts.ts";

/**
 * Put by the backend before and after each matched word of the texts it returns, e.g. "Send the \u0002report\u0003":
 * control characters, which no one types.
 */
const MATCH_START = "\u0002";
const MATCH_END = "\u0003";

/** A ticket matching a search, as returned by the backend. */
export type TicketMatch = {
  id: string;
  /** `null` while it's not planned on a day. */
  day: Day | null;
  /** Its title, with its matched words marked. */
  title: string;
  /** Only if its title has no matched word: the part of its description around its matched words, marked. */
  excerpt: string | null;
};

/** A note matching a search, as returned by the backend. */
export type NoteMatch = {
  day: Day;
  /** The part of its content around its matched words, marked. */
  excerpt: string;
};

/** The tickets and the notes matching a search, the best matches first, as returned by the backend. */
export type CalendarSearchResults = {
  tickets: readonly TicketMatch[];
  notes: readonly NoteMatch[];
  /** Whether some matches were left out: only the best ones are returned. */
  truncated: boolean;
};

/** What the whole workspace has for a search, in the order to show it, as returned by the backend. */
export type WorkspaceSearchResults = {
  tickets: readonly (Pick<TicketMatch, "title" | "excerpt"> & {
    ticket: Ticket;
    /** Whether what's typed is the ID of one of its pages in Notion, e.g. TOD-31. */
    isByNotionId: boolean;
    /** Whether its status in Notion is one of the cancelled ones: it can be completed too. */
    isCancelled: boolean;
  })[];
  /** Whether some tickets were left out: only the best matches are returned. */
  hasMoreTickets: boolean;
  notes: readonly NoteMatch[];
};

/** A month having matches. */
export type MonthMatches = {
  month: Month;
  ticketCount: number;
  noteCount: number;
};

/** The results of a search, as the calendar shows them. */
export type CalendarMatches = {
  /** The matching tickets, by ID. */
  tickets: ReadonlyMap<
    string,
    {
      title: readonly TextPart[];
      /** Why it matches, if not by its title: the matching part of its description. */
      excerpt: readonly TextPart[] | null;
    }
  >;
  /** The matching part of each matching note, by day. */
  notes: ReadonlyMap<Day, readonly TextPart[]>;
  /** The IDs of the matching tickets that have no day, so that are in none of `months`. */
  withoutDay: readonly string[];
  /** The months having matches, most recent first. */
  months: readonly MonthMatches[];
  /** Whether some matches were left out: only the best ones are returned. */
  truncated: boolean;
};

/**
 * Whether `query` has words to search, i.e. letters or digits: the backend finds nothing otherwise, so the calendar
 * is shown as is.
 */
export const hasSearchWords = (query: string): boolean =>
  /[\p{L}\p{N}]/u.test(query);

/** The parts of a text returned by the backend, its matched words being marked. */
export const parseMarkedText = (marked: string): TextPart[] => {
  const parts: TextPart[] = [];
  let match = false;
  let text = "";
  const flush = () => {
    if (!text) return;
    const last = parts.at(-1);
    // E.g. two matched words with nothing between them
    if (last?.match === match) last.text += text;
    else parts.push({ text, match });
    text = "";
  };
  for (const char of marked) {
    if (char === MATCH_START || char === MATCH_END) {
      flush();
      match = char === MATCH_START;
    } else {
      text += char;
    }
  }
  flush();
  return parts;
};

/** Markdown's markers at the start of a line: headings, list items (tasks too), and quotes. */
const LINE_MARKERS =
  /^[ \t]*(?:#{1,6}|[-*+](?:[ \t]+\[[ xX]\])?|\d+[.)]|>)[ \t]+/gm;
/** Markdown's inline markers: emphasis and code. */
const INLINE_MARKERS = /\*\*|__|~~|\*|`/g;
/** Line breaks, with the blank lines and indentation around them. */
const LINE_BREAKS = /\s*\n\s*/g;

/**
 * The excerpt of a Markdown text (a note or a ticket's description), its matched words being marked, as a line of plain
 * text: without Markdown's markers, and its lines separated by "·", e.g. "# Retro\n\nThe *deployment* went well" reads
 * "Retro · The deployment went well".
 */
export const parseExcerpt = (marked: string): TextPart[] => {
  const tidied = marked
    .replace(LINE_MARKERS, "")
    .replace(INLINE_MARKERS, "")
    .replace(LINE_BREAKS, " · ")
    // Without a separator at its ends, e.g. when cut right after a line
    .replace(/^ · | · $/g, "");
  return parseMarkedText(tidied);
};

export const toCalendarMatches = (
  results: CalendarSearchResults,
): CalendarMatches => {
  const months = new Map<Month, MonthMatches>();
  const monthMatches = (day: Day) => {
    const month = monthOf(day);
    let matches = months.get(month);
    if (!matches) {
      matches = { month, ticketCount: 0, noteCount: 0 };
      months.set(month, matches);
    }
    return matches;
  };
  const withoutDay: string[] = [];
  for (const { id, day } of results.tickets) {
    if (day) monthMatches(day).ticketCount++;
    else withoutDay.push(id);
  }
  for (const note of results.notes) monthMatches(note.day).noteCount++;

  return {
    tickets: new Map(
      results.tickets.map((ticket) => [
        ticket.id,
        {
          title: parseMarkedText(ticket.title),
          excerpt:
            ticket.excerpt === null ? null : parseExcerpt(ticket.excerpt),
        },
      ]),
    ),
    notes: new Map(
      results.notes.map((note) => [note.day, parseExcerpt(note.excerpt)]),
    ),
    withoutDay,
    months: [...months.values()].sort((a, b) => b.month.localeCompare(a.month)),
    truncated: results.truncated,
  };
};

/** `results`, with their marked texts in parts. */
export const toWorkspaceMatches = ({
  tickets,
  hasMoreTickets,
  notes,
}: WorkspaceSearchResults) => ({
  tickets: tickets.map(({ title, excerpt, ...found }) => ({
    ...found,
    title: parseMarkedText(title),
    /** Why it matches, if not by its title: the matching part of its description. */
    excerpt: excerpt === null ? undefined : parseExcerpt(excerpt),
  })),
  hasMoreTickets,
  notes: notes.map(({ day, excerpt }) => ({
    day,
    excerpt: parseExcerpt(excerpt),
  })),
});

export type WorkspaceMatches = ReturnType<typeof toWorkspaceMatches>;
