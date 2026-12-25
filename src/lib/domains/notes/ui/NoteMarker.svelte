<script lang="ts">
import { MarkdownContent } from "#core/markdown";
import type { Day } from "#core/time";
import { formatFullDay } from "#core/time";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
import HoverCard from "#shared/ui/organisms/HoverCard.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { formatDateTime } from "#shared/utils/timestamps.ts";
import { notePath } from "../model/paths";
import type { Note } from "../model/types";

/** A day's note, in little: an icon after the day, then the note on hover or click, to read it or open it. */
type NoteMarkerProps = {
  note: Note;
  /** Its note opens as Today's sub-page, the others' as the calendar's. */
  today: Day;
};
const { note, today }: NoteMarkerProps = $props();

const dayName = $derived(formatFullDay(note.day));
let open = $state(false);
</script>

<HoverCard bind:open label={`Note of ${dayName}`} header={`Note · ${dayName}`}>
  {#snippet trigger(attributes)}
    <IconButton
      icon={IconDocumentText}
      label={`Note of ${dayName}`}
      tone="accent"
      size="xs"
      hideTooltip
      {...attributes}
    />
  {/snippet}
  {#snippet children(scroller)}
    <!-- Read only: tasks are checked from the note's page -->
    <MarkdownContent content={note.content} size="sm" {scroller} />
  {/snippet}
  {#snippet footer()}
    <Inline justify="between" gap="md">
      <Text
        as="time"
        size="caption"
        level="muted"
        datetime={note.updatedAt.toISOString()}
      >
        Edited {formatDateTime(note.updatedAt)}
      </Text>
      <Link
        href={notePath(note.day, today)}
        size="small"
        onclick={() => (open = false)}
      >
        Open note →
      </Link>
    </Inline>
  {/snippet}
</HoverCard>
