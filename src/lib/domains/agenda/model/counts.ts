/** E.g. "5 tickets · 3 done". */
export const formatTicketCounts = (
  count: number,
  completedCount: number,
): string =>
  `${count} ${count === 1 ? "ticket" : "tickets"} · ${completedCount} done`;

/** E.g. "5 tickets · 1 note", leaving out what has none: what matches a search. */
export const formatMatchCounts = (
  ticketCount: number,
  noteCount: number,
): string =>
  [
    ticketCount > 0 &&
      `${ticketCount} ${ticketCount === 1 ? "ticket" : "tickets"}`,
    noteCount > 0 && `${noteCount} ${noteCount === 1 ? "note" : "notes"}`,
  ]
    .filter(Boolean)
    .join(" · ");
