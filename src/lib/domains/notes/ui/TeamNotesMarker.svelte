<script lang="ts">
import type { Day } from "#core/time";
import { formatFullDay } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import { HoverPopover } from "#shared/ui/behaviors/hoverPopover.svelte.ts";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import { notePath } from "../model/paths";
import type { TeamNote as TeamNoteType } from "../model/types";
import TeamNote from "./TeamNote.svelte";

/** The notes that teammates share for a day, in little: as `NoteMarker`, for theirs. */
type TeamNotesMarkerProps = {
  day: Day;
  /** Not empty. */
  notes: readonly TeamNoteType[];
  today: Day;
};
const { day, notes, today }: TeamNotesMarkerProps = $props();

const panelId = $props.id();
const dayName = $derived(formatFullDay(day));
const label = $derived(
  `${notes.length === 1 ? "1 note" : `${notes.length} notes`} of your team, ${dayName}`,
);

const popover = new HoverPopover();
</script>

<span
  class="group"
  role="presentation"
  onpointerenter={popover.onpointerenter}
  onpointerleave={popover.onpointerleave}
>
  <Button
    bind:ref={popover.button}
    variant="ghost"
    size="xs"
    class={["marker", popover.open && "open"]}
    aria-label={label}
    aria-expanded={popover.open}
    aria-controls={panelId}
    onclick={popover.onclick}
  >
    <IconUsers />
    {#if notes.length > 1}
      <span aria-hidden="true">{notes.length}</span>
    {/if}
  </Button>
  <div
    bind:this={popover.panel}
    id={panelId}
    popover="manual"
    role="dialog"
    aria-label={label}
    class="panel"
  >
    <span class="heading">Your team · {dayName}</span>
    <ul class="notes">
      {#each popover.open ? notes : [] as note (note.author)}
        <li class="note"><TeamNote {note} /></li>
      {/each}
    </ul>
    <div class="footer">
      <a
        class="open"
        href={notePath(day, today)}
        onclick={() => (popover.open = false)}
      >
        Open the day's notes →
      </a>
    </div>
  </div>
</span>

<style lang="postcss">
  @reference "tailwindcss";

  /* As `NoteMarker`, in the members' color */
  .group {
    @apply flex shrink-0;
  }

  .group :global(.marker) {
    @apply items-center px-1 text-indigo-300 transition-colors hover:text-indigo-200;

    &:global(.open) {
      @apply bg-white/10 text-indigo-200;
    }

    > :global(svg) {
      @apply size-3.5;
    }
  }

  .panel {
    /* Reset popover defaults: positioned by script */
    @apply inset-auto m-0 border-0;
    @apply w-80 max-w-[calc(100vw-2rem)] flex-col gap-2 p-3;
    @apply rounded-lg bg-slate-800/95 shadow-lg ring-1 ring-white/10 backdrop-blur-xl;

    /* Only while shown: a display set otherwise would override the browser's hiding of closed popovers */
    &:popover-open {
      @apply flex;
    }
  }

  .heading {
    @apply text-[11px]/4 font-semibold tracking-wide text-slate-400 uppercase;
  }

  .notes {
    @apply flex max-h-60 flex-col gap-3 overflow-y-auto;
  }

  .note:not(:first-child) {
    @apply border-t border-white/10 pt-3;
  }

  .footer {
    @apply flex justify-end border-t border-white/10 pt-2;
  }

  .open {
    @apply shrink-0 rounded text-xs/4 font-semibold text-indigo-300 transition-colors hover:text-indigo-200;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-500;
  }
</style>
