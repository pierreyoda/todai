import { createInvoker } from "#shared/ipc/invoke.ts";
import type { CalendarSearchResults } from "../model/search";

type AgendaCommands = {
  /**
   * The non-deleted tickets (by their title or description) and the notes having every word of `query`, case and
   * accents ignored, each word also as the start of one ("rep" finds "Report"). Up to 500 tickets and 200 notes, the
   * best matches first. Nothing for a query without words (see `hasSearchWords`).
   */
  search_calendar: {
    args: {
      query: string;
    };
    returns: CalendarSearchResults;
  };
};

export const invokeAgenda = createInvoker<AgendaCommands>("command");
