<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Day } from "#core/time";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import { teamNotesQueryOptions } from "../api/queries";
import TeamNote from "./TeamNote.svelte";

/** The notes that teammates share for a day, under the user's: nothing if there are none. */
type TeamNotesProps = {
  day: Day;
};
const { day }: TeamNotesProps = $props();

const notes = createQuery(() => teamNotesQueryOptions(day, day));
</script>

{#if notes.isError}
  <p class="error" role="alert">
    Could not load the notes of your team: {String(notes.error)}
  </p>
{:else if notes.data && notes.data.length > 0}
  <div class="team-notes">
    <Collapse open headingLevel={2}>
      {#snippet summary()}
        <span class="summary">
          Notes of your team
          <span class="count">{notes.data.length}</span>
        </span>
      {/snippet}
      <ul class="notes">
        {#each notes.data as note (note.author)}
          <li class="note"><TeamNote {note} /></li>
        {/each}
      </ul>
    </Collapse>
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  /* Scrolls within, rather than taking the room of the user's own note */
  .team-notes {
    @apply max-h-2/5 shrink-0 overflow-y-auto px-2 pb-2;
  }

  .summary {
    @apply flex items-baseline gap-2;
  }

  .count {
    @apply text-xs font-medium text-slate-400 tabular-nums;
  }

  .notes {
    @apply grid gap-2 pt-1;
    grid-template-columns: repeat(auto-fit, minmax(min(20rem, 100%), 1fr));
  }

  .note {
    @apply min-w-0 rounded-xl bg-white/3 p-3 ring-1 ring-white/10 ring-inset;
  }

  .error {
    @apply px-2 pb-2 text-sm text-red-400;
  }
</style>
