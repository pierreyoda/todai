import Fuse, { type IFuseOptions, type RangeTuple } from "fuse.js";

import type { Tag } from "#domains/tags";
import { isDefined } from "#shared/utils/isDefined.ts";
import type { Ticket } from "./types";

/** What a ticket is searched by: its own fields, and the names of its tags. */
type TicketSearchDocument = {
  ticket: Ticket;
  tagNames: readonly string[];
};

export type TicketSearchMatch = {
  /** From 0 (perfect match) to 1. */
  score: number;
  /** Characters of the title matching the query, as inclusive ranges: empty if only other fields match. */
  titleRanges: readonly RangeTuple[];
};

/** The tickets matching a query, by ID; `null` for a blank query, which doesn't filter anything. */
export type TicketSearchMatches = ReadonlyMap<
  Ticket["id"],
  TicketSearchMatch
> | null;

const TITLE_KEY = "ticket.title";

const FUSE_OPTIONS: IFuseOptions<TicketSearchDocument> = {
  keys: [
    { name: TITLE_KEY, weight: 0.7 },
    { name: "tagNames", weight: 0.2 },
    { name: "ticket.description", weight: 0.1 },
  ],
  // Matches anywhere in the text, not only near its start
  ignoreLocation: true,
  // "evenement" finds "événement", and the other way around
  ignoreDiacritics: true,
  // Tolerates a typo in a word, but not two in a short one: swapped letters count as two, so "reprot" doesn't find
  // "report", but "report" doesn't find "réparer" either
  threshold: 0.3,
  includeScore: true,
  includeMatches: true,
};

export const createTicketSearch = (
  tickets: readonly Ticket[],
  tags: readonly Tag[],
): ((query: string) => TicketSearchMatches) => {
  // Resolved from the tags list, so a renamed tag is found by its new name
  const tagNames = new Map(tags.map((tag) => [tag.id, tag.name]));
  const fuse = new Fuse(
    tickets.map((ticket) => ({
      ticket,
      tagNames: ticket.tagIds.map((id) => tagNames.get(id)).filter(isDefined),
    })),
    FUSE_OPTIONS,
  );

  return (query) => {
    const pattern = query.trim();
    if (!pattern) return null;
    return new Map(
      fuse.search(pattern).map(({ item, score, matches }) => [
        item.ticket.id,
        {
          score: score ?? 0,
          titleRanges:
            matches?.find((match) => match.key === TITLE_KEY)?.indices ?? [],
        },
      ]),
    );
  };
};

/** The ones of `tickets` in `matches`, in their own order; all of them without a search. */
export const filterTickets = (
  tickets: readonly Ticket[],
  matches: TicketSearchMatches,
): readonly Ticket[] =>
  matches ? tickets.filter((ticket) => matches.has(ticket.id)) : tickets;
