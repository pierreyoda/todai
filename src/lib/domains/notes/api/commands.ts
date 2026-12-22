import type { Day, Month } from "#core/time";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type { Note, TeamNote } from "../model/types";

type NoteCommands = {
  /** `null` if the day has no note. */
  get_note: {
    args: {
      day: Day;
    };
    returns: Note | null;
  };
  /** The notes from `start` to `end` (inclusive), by day. */
  list_notes_between: {
    args: {
      start: Day;
      end: Day;
    };
    returns: Note[];
  };
  /** By day, then by author: none if the workspace is local. */
  list_team_notes_between: {
    args: {
      start: Day;
      end: Day;
    };
    returns: TeamNote[];
  };
  /** Months having notes, those of teammates included, most recent first. */
  list_note_months: {
    args?: never;
    returns: Month[];
  };
  /**
   * Saves `content` as the note of `day`, as typed (not trimmed). A blank `content` deletes the note instead, returning
   * `null`. Saving the same content again leaves its `updatedAt` unchanged.
   */
  save_note: {
    args: {
      day: Day;
      content: string;
    };
    returns: Note | null;
  };
  /** Only marks it, for the next push. `null` if the day has no note. */
  set_note_shared: {
    args: {
      day: Day;
      shared: boolean;
    };
    returns: Note | null;
  };
  /** Whether it's in the team's files, or in the open pull request, as of the last synchronization. */
  is_note_published: {
    args: {
      day: Day;
    };
    returns: boolean;
  };
};

export const invokeNotes = createInvoker<NoteCommands>("command");
