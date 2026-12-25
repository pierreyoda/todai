<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Day } from "#core/time";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Grid from "#shared/ui/wrappers/Grid.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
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
  <InlineMessage tone="danger" variant="plain">
    Could not load the notes of your team: {String(notes.error)}
  </InlineMessage>
{:else if notes.data && notes.data.length > 0}
  <!-- Scrolls within, rather than taking the room of the user's own note -->
  <ScrollArea class="max-h-2/5 shrink-0">
    <Collapse
      open
      level={2}
      heading="Notes of your team"
      summary={String(notes.data.length)}
    >
      <Grid as="ul" minColumn="lg" gap="sm" class="mt-1">
        {#each notes.data as note (note.author)}
          <Card as="li" padding="md"><TeamNote {note} /></Card>
        {/each}
      </Grid>
    </Collapse>
  </ScrollArea>
{/if}
