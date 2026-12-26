import { createMutation, useQueryClient } from "@tanstack/svelte-query";

import type { Day } from "#core/time";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { invokeNotes } from "./commands";
import { noteKeys } from "./queries";

/**
 * Saves `content` as the note of `day`, as typed, or deletes it if blank. Must be called during component
 * initialization.
 *
 * The day is passed with each save, rather than read once saved: a slow save still updates the note it was made for.
 */
export const createSaveNoteMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ day, content }: { day: Day; content: string }) =>
      invokeNotes({ name: "save_note", args: { day, content } }),
    // The saved note (or `null`, once deleted) replaces the cached one, rather than being refetched. The calendar's
    // notes, and the days that have one, are only marked stale: refetched once shown, rather than at each autosave.
    onSuccess: (note, { day }) => {
      queryClient.setQueryData(noteKeys.day(day), note);
      for (const queryKey of [noteKeys.months(), noteKeys.existing()])
        void queryClient.invalidateQueries({ queryKey, refetchType: "none" });
    },
  }));
};

/** Shares the note of a day with the team, or stops sharing it. Must be called during component initialization. */
export const createShareNoteMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: ({ day, shared }: { day: Day; shared: boolean }) =>
      invokeNotes({ name: "set_note_shared", args: { day, shared } }),
    onSuccess: (note, { day, shared }) => {
      queryClient.setQueryData(noteKeys.day(day), note);
      // Said before it's too late to change one's mind
      if (note && shared)
        toasts.show("Once pushed, GitHub keeps every version of this note");
    },
    onError: (_, { shared }) => {
      toasts.show(
        shared
          ? "Could not share this note"
          : "Could not stop sharing this note",
        { tone: "error" },
      );
    },
  }));
};
