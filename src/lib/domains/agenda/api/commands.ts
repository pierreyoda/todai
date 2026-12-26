import { createInvoker } from "#shared/ipc/invoke.ts";
import type {
  CalendarSearchResults,
  WorkspaceSearchResults,
} from "../model/search";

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
  /**
   * The tickets and the notes as `search_calendar`, but only the best ones: up to 8 tickets, those left to do first, and
   * 4 notes. Also finds the tickets by the ID of their page in Notion, before the others.
   */
  search_palette: {
    args: {
      query: string;
    };
    returns: WorkspaceSearchResults;
  };
};

export const invokeAgenda = createInvoker<AgendaCommands>("command");
