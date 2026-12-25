<script lang="ts">
import type { Day } from "#core/time";
import { formatFullDay } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import Divider from "#shared/ui/atoms/Divider.svelte";
import Icon from "#shared/ui/atoms/Icon.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import HoverCard from "#shared/ui/organisms/HoverCard.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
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

const dayName = $derived(formatFullDay(day));
const label = $derived(
  `${notes.length === 1 ? "1 note" : `${notes.length} notes`} of your team, ${dayName}`,
);

let open = $state(false);
</script>

<HoverCard bind:open {label} header={`Your team · ${dayName}`}>
  {#snippet trigger(attributes)}
    <Button variant="ghost" size="xs" aria-label={label} {...attributes}>
      <!-- In the color of the members -->
      <Icon icon={IconUsers} hue="purple" />
      {#if notes.length > 1}{notes.length}{/if}
    </Button>
  {/snippet}
  <Stack as="ul" gap="md">
    {#each notes as note, index (note.author)}
      <Stack as="li" gap="md">
        {#if index > 0}<Divider strength="subtle" />{/if}
        <TeamNote {note} size="sm" />
      </Stack>
    {/each}
  </Stack>
  {#snippet footer()}
    <Inline justify="end">
      <Link
        href={notePath(day, today)}
        size="small"
        onclick={() => (open = false)}
      >
        Open the day's notes →
      </Link>
    </Inline>
  {/snippet}
</HoverCard>
