<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { onMount } from "svelte";
import { MarkdownCheatsheet, MarkdownSplitEditor } from "#core/markdown";
import type { Day } from "#core/time";
import { dateToTodaiDate, formatFullDay } from "#core/time";
import { teamQueryOptions } from "#domains/team";
import { beforeWorkspaceSwitch } from "#domains/workspaces";
import Divider from "#shared/ui/atoms/Divider.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import SaveStatus from "#shared/ui/molecules/SaveStatus.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import UnsavedLeaveModal from "#shared/ui/organisms/UnsavedLeaveModal.svelte";
import Page from "#shared/ui/wrappers/Page.svelte";
import PageHeader from "#shared/ui/wrappers/PageHeader.svelte";
import { Autosave } from "#shared/utils/autosave.svelte.ts";
import { Confirmation } from "#shared/utils/confirmation.svelte.ts";
import { beforeNavigate, goto } from "$app/navigation";
import { createSaveNoteMutation } from "../api/mutations";
import type { Note } from "../model/types";
import { noteDrafts } from "../state/noteDrafts.svelte";
import NoteSharing from "./NoteSharing.svelte";
import TeamNotes from "./TeamNotes.svelte";

type NotePanelProps = {
  day: Day;
  /** The note of `day` (`null` if it has none), loaded before, then kept up to date with its saves. */
  note: Note | null;
};
const { day, note }: NotePanelProps = $props();

// Today's, or a past day's, opened from the calendar: fixed once opened, like the day itself
// svelte-ignore state_referenced_locally: fixed once mounted
const isToday = day === dateToTodaiDate(new Date());
// svelte-ignore state_referenced_locally: fixed once mounted
const noteName = isToday ? "Today's note" : `The note of ${formatFullDay(day)}`;

const team = createQuery(() => teamQueryOptions);
const saveNote = createSaveNoteMutation();
// svelte-ignore state_referenced_locally: the draft starts from the loaded note, then is the one written
const autosave = new Autosave(note?.content ?? "", (content) =>
  saveNote.mutateAsync({ day, content }),
);

// Whether the day has a note then shows what's written, e.g. in the side panel, rather than waiting for its autosave
onMount(() => noteDrafts.open(day, () => autosave.draft));

// Dismissed until the next failure
let errorDismissed = $state(false);
$effect(() => {
  if (autosave.status !== "error") errorDismissed = false;
});

/** Whether to leave although the draft couldn't be saved. */
const leaving = new Confirmation();
/** Once confirmed, leaving isn't held anymore. */
let leavingAnyway = false;

/** Saves the draft before leaving, or asks to leave without it if that fails: whether to leave. */
const saveBeforeLeaving = async () =>
  (await autosave.flush()) || (await leaving.ask());

/** Once left without it for another workspace: the draft must not be saved in that one's database. */
let draftDiscarded = false;
// Switching to another workspace too, which then shows its own note
onMount(() =>
  beforeWorkspaceSwitch(async () => {
    const leave = await saveBeforeLeaving();
    if (leave && autosave.dirty) draftDiscarded = true;
    return leave;
  }),
);

// Leaving the page waits for the draft to be saved
beforeNavigate((navigation) => {
  // Reloading or quitting can't wait: saved in the background, on destroy
  if (
    leavingAnyway ||
    !autosave.dirty ||
    navigation.type === "leave" ||
    !navigation.to
  )
    return;
  navigation.cancel();
  const to = navigation.to.url;
  void saveBeforeLeaving().then((leave) => {
    if (!leave) return;
    leavingAnyway = true;
    void goto(to);
  });
});

onMount(() => {
  // Closing the window too. Quitting the app (⌘Q) doesn't: it can't be intercepted.
  const unlisten = getCurrentWindow().onCloseRequested(async (event) => {
    if (!(await saveBeforeLeaving())) event.preventDefault();
  });
  return () => {
    void unlisten.then((stop) => stop());
    // Destroyed without navigating away first (e.g. reloading): saved in the background, as the save outlives it
    if (!draftDiscarded) void autosave.flush();
  };
});
</script>

<Page scroll={false} padding="xl" gap="md">
  <PageHeader
    title={isToday ? "Today's note" : "Note"}
    back={isToday ? undefined : { href: "/calendar", label: "Calendar" }}
  >
    {#snippet meta()}
      <Text as="time" level="muted" datetime={day}>{formatFullDay(day)}</Text>
    {/snippet}
    {#snippet actions()}
      {#if team.data}
        <NoteSharing
          {day}
          shared={note?.shared ?? false}
          blank={autosave.draft.trim() === ""}
          save={() => autosave.flush()}
        />
        <Divider orientation="vertical" aria-hidden="true" class="h-4 self-center" />
      {/if}
      <SaveStatus status={autosave.status} savedAt={note?.updatedAt} />
      <MarkdownCheatsheet />
    {/snippet}
  </PageHeader>
  {#if autosave.status === "error" && !errorDismissed}
    <ErrorBanner
      title={`Could not save ${isToday ? "today's note" : "this note"}`}
      error={autosave.error}
      hint="Your text is kept here: it's saved again with your next edit."
      action={{ label: "Try again", onClick: () => void autosave.flush() }}
      onDismiss={() => (errorDismissed = true)}
    />
  {/if}
  <MarkdownSplitEditor
    bind:value={autosave.draft}
    placeholder={"Write about your day…\n\n# Headings, **bold**, - lists, - [ ] tasks"}
    autofocus
    emptyTitle={`A blank page for ${isToday ? "today" : formatFullDay(day)}`}
    emptyHint="it shows up here, rendered, and saves as you type."
  />
  {#if team.data}
    <TeamNotes {day} />
  {/if}
</Page>
<UnsavedLeaveModal
  bind:show={leaving.shown}
  name={noteName}
  error={autosave.error}
  onLeave={() => leaving.answer(true)}
/>
